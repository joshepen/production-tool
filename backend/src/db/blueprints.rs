use crate::db::ChangeError;
use sqlx::{MySqlConnection, query};
use std::collections::{HashMap, HashSet};

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct BlueprintPart {
    pub part_id: i32,
    pub quantity: i32,
    /// The operation it is needed for, counted from 1.
    pub step_order: i32,
}

/// How one unit of a part is made: the parts needed at each step,
/// and the work centers that do the operations, in order.
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Blueprint {
    pub parts: Vec<BlueprintPart>,
    pub work_center_ids: Vec<i32>,
}

/// A blueprint together with the part it makes.
#[derive(serde::Serialize)]
pub struct StoredBlueprint {
    pub part_id: i32,
    #[serde(flatten)]
    pub blueprint: Blueprint,
}

/// One work order of a product order, with quantities in total.
#[derive(Debug, PartialEq)]
pub struct PlannedWorkOrder {
    pub part_id: i32,
    pub quantity: i32,
    pub parts: Vec<BlueprintPart>,
    pub work_center_ids: Vec<i32>,
}

pub async fn get_blueprints(pool: &sqlx::MySqlPool) -> Result<Vec<StoredBlueprint>, sqlx::Error> {
    // One transaction, so that the queries see the same version of the data.
    let mut tx = pool.begin().await?;
    let blueprints = load_all(&mut tx).await?;
    tx.commit().await?;
    return Ok(blueprints);
}

pub async fn load_all(conn: &mut MySqlConnection) -> Result<Vec<StoredBlueprint>, sqlx::Error> {
    let rows = query!("SELECT id, part_id FROM blueprints ORDER BY id")
        .fetch_all(&mut *conn)
        .await?;
    let part_rows =
        query!("SELECT blueprint_id, step_order, part_id, quantity FROM blueprint_parts ORDER BY step_order, part_id")
            .fetch_all(&mut *conn)
            .await?;
    let operation_rows = query!(
        "SELECT blueprint_id, work_center_id FROM blueprint_operations ORDER BY blueprint_id, step_order"
    )
    .fetch_all(&mut *conn)
    .await?;

    let mut parts: HashMap<i32, Vec<BlueprintPart>> = HashMap::new();
    for row in part_rows {
        parts
            .entry(row.blueprint_id)
            .or_default()
            .push(BlueprintPart {
                part_id: row.part_id,
                step_order: row.step_order,
                quantity: row.quantity,
            });
    }
    let mut work_center_ids: HashMap<i32, Vec<i32>> = HashMap::new();
    for row in operation_rows {
        work_center_ids
            .entry(row.blueprint_id)
            .or_default()
            .push(row.work_center_id);
    }

    return Ok(rows
        .into_iter()
        .map(|row| StoredBlueprint {
            part_id: row.part_id,
            blueprint: Blueprint {
                parts: parts.remove(&row.id).unwrap_or_default(),
                work_center_ids: work_center_ids.remove(&row.id).unwrap_or_default(),
            },
        })
        .collect());
}

/// Replaces the blueprint of a part. An empty one is not stored: the part is
/// then bought in. Call `lock_parts` first when changing an existing part.
pub async fn save(
    conn: &mut MySqlConnection,
    part_id: i32,
    blueprint: &Blueprint,
) -> Result<(), ChangeError> {
    if blueprint.work_center_ids.is_empty() && !blueprint.parts.is_empty() {
        return Err(ChangeError::Conflict(
            "A blueprint that needs parts must have at least one operation.",
        ));
    }
    let operations = 1..=blueprint.work_center_ids.len() as i32;
    if !blueprint
        .parts
        .iter()
        .all(|p| operations.contains(&p.step_order))
    {
        return Err(ChangeError::Conflict(
            "Each needed part must be used at one of the operations.",
        ));
    }

    query!("DELETE FROM blueprints WHERE part_id = ?", part_id)
        .execute(&mut *conn)
        .await?;
    if blueprint.work_center_ids.is_empty() {
        return Ok(());
    }

    let blueprint_id = query!("INSERT INTO blueprints (part_id) VALUES (?)", part_id)
        .execute(&mut *conn)
        .await?
        .last_insert_id();

    for (index, work_center_id) in blueprint.work_center_ids.iter().enumerate() {
        query!(
            "INSERT INTO blueprint_operations (blueprint_id, step_order, work_center_id) VALUES (?, ?, ?)",
            blueprint_id,
            (index + 1) as i32,
            work_center_id
        )
        .execute(&mut *conn)
        .await?;
    }
    for part in &blueprint.parts {
        query!(
            "INSERT INTO blueprint_parts (blueprint_id, step_order, part_id, quantity) VALUES (?, ?, ?, ?)",
            blueprint_id,
            part.step_order,
            part.part_id,
            part.quantity
        )
        .execute(&mut *conn)
        .await?;
    }

    if needs_itself(&load_all(conn).await?, part_id) {
        return Err(ChangeError::Conflict(
            "A part cannot need itself, directly or through other parts.",
        ));
    }
    return Ok(());
}

/// Serializes changes to blueprints, orders, operations and stock, so that two
/// changes at once can't form a cycle together or allocate the same stock.
/// Must come before any plain read in the transaction, or later checks would
/// read data from before the lock.
pub async fn lock_parts(conn: &mut MySqlConnection) -> Result<(), sqlx::Error> {
    query!("SELECT id FROM parts FOR UPDATE")
        .fetch_all(conn)
        .await?;
    return Ok(());
}

fn by_part(blueprints: &[StoredBlueprint]) -> HashMap<i32, &Blueprint> {
    return blueprints
        .iter()
        .map(|b| (b.part_id, &b.blueprint))
        .collect();
}

fn needs_itself(blueprints: &[StoredBlueprint], part_id: i32) -> bool {
    let by_part = by_part(blueprints);
    let mut seen = HashSet::new();
    let mut to_visit = vec![part_id];
    while let Some(id) = to_visit.pop() {
        for part in by_part.get(&id).map_or(&[][..], |b| &b.parts) {
            if part.part_id == part_id {
                return true;
            }
            if seen.insert(part.part_id) {
                to_visit.push(part.part_id);
            }
        }
    }
    return false;
}

/// The work orders needed to make one unit of a part: one for the part itself,
/// and one per part needed along the way that has a blueprint, with the
/// quantities from everywhere it is needed added up. Each comes after the ones
/// it depends on, so the part itself is last. Empty if it has no blueprint.
pub fn plan_work_orders(
    blueprints: &[StoredBlueprint],
    part_id: i32,
) -> Result<Vec<PlannedWorkOrder>, ChangeError> {
    /// Adds a part to `order` after the parts it needs, unless it is bought in.
    fn visit(
        part_id: i32,
        by_part: &HashMap<i32, &Blueprint>,
        seen: &mut HashSet<i32>,
        order: &mut Vec<i32>,
    ) {
        let Some(blueprint) = by_part.get(&part_id) else {
            return;
        };
        if seen.insert(part_id) {
            for part in &blueprint.parts {
                visit(part.part_id, by_part, seen, order);
            }
            order.push(part_id);
        }
    }

    let by_part = by_part(blueprints);
    let mut order = vec![];
    visit(part_id, &by_part, &mut HashSet::new(), &mut order);

    // From the ordered part down, so that a part's total is final before it is used
    // to work out what the part itself needs.
    let too_many = || ChangeError::Conflict("The order needs too many of one part.");
    let mut totals: HashMap<i32, i32> = HashMap::from([(part_id, 1)]);
    let mut planned = vec![];
    for part_id in order.into_iter().rev() {
        let blueprint = by_part[&part_id];
        let quantity = totals[&part_id];
        let mut parts = vec![];
        for part in &blueprint.parts {
            let needed = part.quantity.checked_mul(quantity).ok_or_else(too_many)?;
            let total = totals.entry(part.part_id).or_insert(0);
            *total = total.checked_add(needed).ok_or_else(too_many)?;
            parts.push(BlueprintPart {
                part_id: part.part_id,
                step_order: part.step_order,
                quantity: needed,
            });
        }
        planned.push(PlannedWorkOrder {
            part_id,
            quantity,
            parts,
            work_center_ids: blueprint.work_center_ids.clone(),
        });
    }
    planned.reverse();
    return Ok(planned);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blueprint(part_id: i32, parts: &[(i32, i32)]) -> StoredBlueprint {
        return StoredBlueprint {
            part_id,
            blueprint: Blueprint {
                parts: needs(parts),
                work_center_ids: vec![1],
            },
        };
    }

    fn needs(parts: &[(i32, i32)]) -> Vec<BlueprintPart> {
        return parts
            .iter()
            .map(|&(part_id, quantity)| BlueprintPart {
                step_order: 1,
                part_id,
                quantity,
            })
            .collect();
    }

    #[test]
    fn plan_adds_up_shared_parts_and_puts_dependencies_first() {
        // Part 3 is needed by parts 10, 1 and 2; 4 is bought in. Part 11 needs
        // the ordered part, which must not add anything to the order.
        let blueprints = [
            blueprint(10, &[(3, 1), (1, 2), (2, 1)]),
            blueprint(11, &[(10, 2)]),
            blueprint(1, &[(3, 4), (2, 1)]),
            blueprint(2, &[(3, 1), (4, 5)]),
            blueprint(3, &[]),
        ];
        let plan = plan_work_orders(&blueprints, 10).ok().unwrap();
        let summary: Vec<_> = plan
            .iter()
            .map(|w| (w.part_id, w.quantity, w.parts.clone()))
            .collect();
        assert_eq!(
            summary,
            [
                (3, 12, needs(&[])),
                (2, 3, needs(&[(3, 3), (4, 15)])),
                (1, 2, needs(&[(3, 8), (2, 2)])),
                (10, 1, needs(&[(3, 1), (1, 2), (2, 1)])),
            ]
        );
    }

    #[test]
    fn plan_is_empty_without_blueprint_and_refuses_overflow() {
        assert!(plan_work_orders(&[], 1).ok().unwrap().is_empty());
        let blueprints = [blueprint(10, &[(1, i32::MAX)]), blueprint(1, &[(2, 2)])];
        assert!(plan_work_orders(&blueprints, 10).is_err());
    }

    #[test]
    fn plan_keeps_steps_and_adds_up_a_part_used_at_several() {
        let mut ordered = blueprint(10, &[(1, 2), (4, 3), (1, 5)]);
        ordered.blueprint.work_center_ids = vec![1, 2];
        ordered.blueprint.parts[2].step_order = 2;
        let needed = ordered.blueprint.parts.clone();
        let plan = plan_work_orders(&[ordered, blueprint(1, &[])], 10)
            .ok()
            .unwrap();
        assert_eq!((plan[0].part_id, plan[0].quantity), (1, 7));
        assert_eq!(plan[1].parts, needed);
    }

    #[test]
    fn finds_direct_and_indirect_cycles() {
        assert!(needs_itself(&[blueprint(1, &[(1, 1)])], 1));
        let blueprints = [blueprint(1, &[(2, 1), (3, 1)]), blueprint(2, &[(3, 1)])];
        assert!(!needs_itself(&blueprints, 1));
        let mut cyclic = Vec::from(blueprints);
        cyclic.push(blueprint(3, &[(1, 1)]));
        assert!(needs_itself(&cyclic, 1));
    }
}
