USE pt;

-- Users and groups share the principals ID space, so their IDs are written out here.
-- Admin must be 1 (ADMIN_GROUP_ID in the backend).
INSERT INTO principals (id) VALUES
  (1), (2), (3), (4), (5), (6), (7), (8), (9), (22), (23), (24), (25), (28), (29), (30), (31), (32);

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
  (31, "Research & Development");

INSERT INTO users (id, first_name, last_name, hired_at) VALUES
  (2, "Jane", "Doe", "2026-01-02"),
  (3, "Terry", "Davis", "2026-01-03"),
  (4, "Jack", "Daniels", "2026-01-04"),
  (5, "John", "Doe", "2026-01-01"),
  (29, "Super", "User", "2026-12-23"),
  (32, "Operations", "Guy", "2026-12-23");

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
  (23, 25);  -- Shop > Fitter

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
  SELECT id, 7 FROM permissions WHERE name = "hr.write";
INSERT INTO permission_grants (permission_id, principal_id)
  SELECT id, 30 FROM permissions WHERE name = "hr.read";

-- The arm in the seeded order has already used one steel sheet.
INSERT INTO parts (id, name, description, is_final_product, on_hand) VALUES
  (1, "TMNT Left Arm", NULL, FALSE, 0),
  (2, "Teenage Mutant Ninja Turtle Action Figure", NULL, TRUE, 0),
  (3, "Gun", NULL, TRUE, 0),
  (4, "Steel Sheet", "Raw sheet metal for fabrication", FALSE, 39),
  (5, "Bracket", "Machined mounting bracket", FALSE, 50),
  (6, "M4 Screw", "Fastener for final assembly", FALSE, 500);

INSERT INTO statuses (name) VALUES ("Not Started");
INSERT INTO statuses (name) VALUES ("Waiting");
INSERT INTO statuses (name) VALUES ("In Progress");
INSERT INTO statuses (name) VALUES ("Completed");

INSERT INTO work_centers (name, description) VALUES ("Welding", "Welding station for metal fabrication");
INSERT INTO work_centers (name, description) VALUES ("Painting", "Paint booth for finishing");
INSERT INTO work_centers (name, description) VALUES ("Assembly", "Final assembly station");
INSERT INTO work_centers (name, description) VALUES ("Quality Control", "Inspection and testing station");
INSERT INTO work_centers (name, description) VALUES ("Machining", "CNC machining center");

INSERT INTO blueprints (id, part_id) VALUES (1, 1), (2, 2), (3, 3);
INSERT INTO blueprint_operations (blueprint_id, step_order, work_center_id) VALUES
  (1, 1, 1), (1, 2, 2), (1, 3, 3),
  (2, 1, 1), (2, 2, 2), (2, 3, 3), (2, 4, 4),
  (3, 1, 1), (3, 2, 5), (3, 3, 3), (3, 4, 4);
-- The arm is welded from a steel sheet. The figure needs a sheet for welding, and an arm
-- and screws for assembly.
INSERT INTO blueprint_parts (blueprint_id, step_order, part_id, quantity) VALUES
  (1, 1, 4, 1),
  (2, 1, 4, 1), (2, 3, 1, 1), (2, 3, 6, 4),
  (3, 1, 4, 2), (3, 3, 5, 1), (3, 3, 6, 6);

-- One order for the action figure, with the work orders the backend would create for it.
-- The arm's first operation is done, so its work order is In Progress. The figure's can start
-- too, since it only needs the arm at step 3. Statuses: 1 Not Started, 2 Waiting, 3 In Progress, 4 Completed.
INSERT INTO product_orders (id, address, part_id, status_id, created_at) VALUES
  (1, "The White House", 2, 1, "2026-12-23 15:21:48");
INSERT INTO work_orders (id, product_order_id, part_id, quantity, status_id, started_at) VALUES
  (1, 1, 1, 1, 3, "2026-12-23 16:15:25"),
  (2, 1, 2, 1, 1, NULL);
INSERT INTO operations (id, work_order_id, step_order, work_center_id, status_id, assignee_id, started_at, completed_at) VALUES
  (1, 1, 1, 1, 4, 29, "2026-12-23 16:15:25", "2026-12-23 16:15:32"),
  (2, 1, 2, 2, 1, 32, NULL, NULL),
  (3, 1, 3, 3, 1, NULL, NULL, NULL),
  (4, 2, 1, 1, 1, NULL, NULL, NULL),
  (5, 2, 2, 2, 1, NULL, NULL, NULL),
  (6, 2, 3, 3, 1, NULL, NULL, NULL),
  (7, 2, 4, 4, 1, NULL, NULL, NULL);
INSERT INTO operation_parts (operation_id, part_id, quantity, allocated, consumed) VALUES
  (1, 4, 1, 0, TRUE),
  (4, 4, 1, 1, FALSE), (6, 1, 1, 0, FALSE), (6, 6, 4, 4, FALSE);
