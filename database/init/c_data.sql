USE pt;

-- Users and groups share the principals ID space, so their IDs are written out here.
-- Admin must be 1 (ADMIN_GROUP_ID in the backend).
INSERT INTO principals (id) VALUES
  (1), (2), (3), (4), (5), (6), (7), (8), (9), (22), (23), (24), (25), (28), (29), (30), (31), (32), (33);

INSERT INTO user_groups (id, name) VALUES
  (1, "Admin"),
  (6, "Operations"),
  (7, "HR"),
  (8, "Sales"),
  (9, "Accounting"),
  (22, "Office"),
  (23, "Shop"),
  (24, "Welder"),
  (25, "Fitter"),
  (28, "Accounting Manager"),
  (30, "All Users"),
  (31, "Research & Development"),
  (33, "Shipping & Receiving");

INSERT INTO users (id, first_name, last_name, hired_at) VALUES
  (2, "Jane", "Doe", "2026-01-02"),
  (3, "Terry", "Davis", "2026-01-03"),
  (4, "Jack", "Daniels", "2026-01-04"),
  (5, "John", "Doe", "2026-01-01"),
  (29, "Super", "User", "2026-12-23 01:38:39"),
  (32, "Operations", "Guy", "2026-12-23 15:30:45");

-- Groups in groups. All Users is the top of the tree.
INSERT INTO group_memberships (group_id, member_id) VALUES
  (30, 1),   -- All Users > Admin
  (30, 22),  -- All Users > Office
  (30, 23),  -- All Users > Shop
  (22, 6),   -- Office > Operations
  (22, 7),   -- Office > HR
  (22, 8),   -- Office > Sales
  (22, 9),   -- Office > Accounting
  (22, 31),  -- Office > Research & Development
  (9, 28),   -- Accounting > Accounting Manager
  (23, 24),  -- Shop > Welder
  (23, 25),  -- Shop > Fitter
  (23, 33);  -- Shop > Shipping & Receiving

-- Users in groups. Admin must always contain a user.
INSERT INTO group_memberships (group_id, member_id) VALUES
  (1, 29),   -- Admin: Super User
  (6, 32),   -- Operations: Operations Guy
  (7, 2),    -- HR: Jane Doe
  (8, 2),    -- Sales: Jane Doe
  (8, 4),    -- Sales: Jack Daniels
  (9, 5),    -- Accounting: John Doe
  (31, 3);   -- Research & Development: Terry Davis

-- Only the names needed by the grants below. The Perm enum in backend/src/db/permissions.rs
-- is the real list: at startup the backend fills in descriptions, adds missing permissions,
-- and deletes any (with their grants) that are not in the enum.
INSERT INTO permissions (name) VALUES
  ("permissions.manage"),
  ("hr.read"),
  ("hr.write"),
  ("inventory.read"),
  ("inventory.write"),
  ("parts.read"),
  ("parts.write"),
  ("operations.read"),
  ("operations.write");

-- Admin gets everything.
INSERT INTO permission_grants (permission_id, principal_id)
  SELECT id, 1 FROM permissions;
INSERT INTO permission_grants (permission_id, principal_id)
  SELECT id, 6 FROM permissions WHERE name IN ("operations.read", "operations.write");
INSERT INTO permission_grants (permission_id, principal_id)
  SELECT id, 7 FROM permissions WHERE name IN ("hr.read", "hr.write");
INSERT INTO permission_grants (permission_id, principal_id)
  SELECT id, 22 FROM permissions WHERE name IN ("inventory.read", "parts.read");
INSERT INTO permission_grants (permission_id, principal_id)
  SELECT id, 30 FROM permissions WHERE name = "hr.read";
INSERT INTO permission_grants (permission_id, principal_id)
  SELECT id, 33 FROM permissions WHERE name IN ("inventory.read", "inventory.write");

INSERT INTO parts (id, name, description, is_final_product, on_hand) VALUES
  (1, "TMNT Left Arm", NULL, FALSE, 0),
  (2, "Teenage Mutant Ninja Turtle Action Figure", NULL, TRUE, 0),
  (3, "Gun", NULL, TRUE, 0),
  (4, "Trigger", NULL, FALSE, 3),
  (5, "TMNT Right Arm", NULL, FALSE, 0);

-- Not Started must be 1, the default of the status_id columns. The backend finds the
-- statuses by name.
INSERT INTO statuses (id, name) VALUES
  (1, "Not Started"),
  (4, "Waiting"),
  (5, "In Progress"),
  (6, "Completed");

INSERT INTO work_centers (name, description) VALUES ("Welding", "Welding station for metal fabrication");
INSERT INTO work_centers (name, description) VALUES ("Painting", "Paint booth for finishing");
INSERT INTO work_centers (name, description) VALUES ("Assembly", "Final assembly station");
INSERT INTO work_centers (name, description) VALUES ("Quality Control", "Inspection and testing station");
INSERT INTO work_centers (name, description) VALUES ("Machining", "CNC machining center");

-- The trigger has no blueprint, so it is bought in.
INSERT INTO blueprints (id, part_id) VALUES (3, 1), (5, 3), (6, 5), (7, 2);
INSERT INTO blueprint_operations (blueprint_id, step_order, work_center_id) VALUES
  (3, 1, 1), (3, 2, 2), (3, 3, 3),
  (5, 1, 1), (5, 2, 5), (5, 3, 3), (5, 4, 4),
  (6, 1, 1), (6, 2, 2), (6, 3, 3),
  (7, 1, 1), (7, 2, 2), (7, 3, 3), (7, 4, 4);
-- The gun needs a trigger. The figure needs a left arm at step 1 and a right arm at step 3.
INSERT INTO blueprint_parts (blueprint_id, step_order, part_id, quantity) VALUES
  (5, 1, 4, 1),
  (7, 1, 1, 1), (7, 3, 5, 1);

-- An order for the action figure and one for the gun. Both arms are being made. The figure's
-- work order is Waiting for the left arm, and needs the right arm at step 3. The gun can be
-- started, since a trigger from stock is allocated to it.
-- Statuses: 1 Not Started, 4 Waiting, 5 In Progress, 6 Completed.
INSERT INTO product_orders (id, address, part_id, status_id, created_at) VALUES
  (6, "", 2, 1, "2026-12-24 14:11:57"),
  (7, "", 3, 1, "2026-12-24 14:12:02");
INSERT INTO work_orders (id, product_order_id, part_id, quantity, status_id, started_at) VALUES
  (9, 6, 1, 1, 5, "2026-12-24 14:13:26"),
  (10, 6, 5, 1, 5, "2026-12-24 14:13:35"),
  (11, 6, 2, 1, 4, NULL),
  (12, 7, 3, 1, 1, NULL);
INSERT INTO operations (id, work_order_id, step_order, work_center_id, status_id, assignee_id, started_at, completed_at) VALUES
  (23, 9, 1, 1, 6, 4, "2026-12-24 14:13:26", "2026-12-24 14:13:29"),
  (24, 9, 2, 2, 1, 2, NULL, NULL),
  (25, 9, 3, 3, 1, 5, NULL, NULL),
  (26, 10, 1, 1, 6, 32, "2026-12-24 14:13:35", "2026-12-24 14:13:36"),
  (27, 10, 2, 2, 6, 4, "2026-12-24 14:13:37", "2026-12-24 14:13:39"),
  (28, 10, 3, 3, 1, 2, NULL, NULL),
  (29, 11, 1, 1, 1, 5, NULL, NULL),
  (30, 11, 2, 2, 1, 5, NULL, NULL),
  (31, 11, 3, 3, 1, 5, NULL, NULL),
  (32, 11, 4, 4, 1, 29, NULL, NULL),
  (33, 12, 1, 1, 1, 3, NULL, NULL),
  (34, 12, 2, 5, 1, 2, NULL, NULL),
  (35, 12, 3, 3, 1, 4, NULL, NULL),
  (36, 12, 4, 4, 1, 32, NULL, NULL);
INSERT INTO operation_parts (operation_id, part_id, quantity, allocated, consumed) VALUES
  (29, 1, 1, 0, FALSE),
  (31, 5, 1, 0, FALSE),
  (33, 4, 1, 1, FALSE);
