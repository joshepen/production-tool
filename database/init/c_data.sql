USE pt;

INSERT INTO principals () VALUES ();
INSERT INTO user_groups (id, name) VALUES (LAST_INSERT_ID(), "Admin");

INSERT INTO principals () VALUES ();
INSERT INTO users (id, first_name, last_name, hired_at) VALUES (LAST_INSERT_ID(), "Jane", "Doe", "2026-01-02");
INSERT INTO principals () VALUES ();
INSERT INTO users (id, first_name, last_name, hired_at) VALUES (LAST_INSERT_ID(), "Terry", "Davis", "2026-01-03");
INSERT INTO principals () VALUES ();
INSERT INTO users (id, first_name, last_name, hired_at) VALUES (LAST_INSERT_ID(), "Jack", "Daniels", "2026-01-04");
INSERT INTO principals () VALUES ();
INSERT INTO users (id, first_name, last_name, hired_at) VALUES (LAST_INSERT_ID(), "John", "Doe", "2026-01-01");

INSERT INTO principals () VALUES ();
INSERT INTO user_groups (id, name) VALUES (LAST_INSERT_ID(), "Operations");
INSERT INTO principals () VALUES ();
INSERT INTO user_groups (id, name) VALUES (LAST_INSERT_ID(), "HR");
INSERT INTO principals () VALUES ();
INSERT INTO user_groups (id, name) VALUES (LAST_INSERT_ID(), "Sales");
INSERT INTO principals () VALUES ();
INSERT INTO user_groups (id, name) VALUES (LAST_INSERT_ID(), "Accounting");

-- All Users is the top of the group tree: every other top-level group is a member.
INSERT INTO principals () VALUES ();
SET @all_users = LAST_INSERT_ID();
INSERT INTO user_groups (id, name) VALUES (@all_users, "All Users");
INSERT INTO group_memberships (group_id, member_id)
  SELECT @all_users, id FROM user_groups WHERE id <> @all_users;

-- Admin is principal 1 (ADMIN_GROUP_ID in the backend). It must always contain a user.
INSERT INTO group_memberships (group_id, member_id) VALUES (1, 2);

-- Permissions, and Admin's grant of permissions.manage, are created by the backend at
-- startup from the Perm enum in backend/src/db/permissions.rs.

INSERT INTO products (name) VALUES ("Teenage Mutant Ninja Turtle Action Figure");
INSERT INTO products (name) VALUES ("Gun");

INSERT INTO statuses (name) VALUES ("Not Started");
INSERT INTO statuses (name) VALUES ("Started");
INSERT INTO statuses (name) VALUES ("Pending");
INSERT INTO statuses (name) VALUES ("Waiting");
INSERT INTO statuses (name) VALUES ("In Progress");
INSERT INTO statuses (name) VALUES ("Completed");

INSERT INTO work_centers (name, description) VALUES ("Welding", "Welding station for metal fabrication");
INSERT INTO work_centers (name, description) VALUES ("Painting", "Paint booth for finishing");
INSERT INTO work_centers (name, description) VALUES ("Assembly", "Final assembly station");
INSERT INTO work_centers (name, description) VALUES ("Quality Control", "Inspection and testing station");
INSERT INTO work_centers (name, description) VALUES ("Machining", "CNC machining center");

INSERT INTO product_work_centers (product_id, step_order, work_center_id) VALUES (1, 1, 1);
INSERT INTO product_work_centers (product_id, step_order, work_center_id) VALUES (1, 2, 2);
INSERT INTO product_work_centers (product_id, step_order, work_center_id) VALUES (1, 3, 3);
INSERT INTO product_work_centers (product_id, step_order, work_center_id) VALUES (1, 4, 4);
INSERT INTO product_work_centers (product_id, step_order, work_center_id) VALUES (2, 1, 1);
INSERT INTO product_work_centers (product_id, step_order, work_center_id) VALUES (2, 2, 5);
INSERT INTO product_work_centers (product_id, step_order, work_center_id) VALUES (2, 3, 3);
INSERT INTO product_work_centers (product_id, step_order, work_center_id) VALUES (2, 4, 4);

INSERT INTO product_orders (address, product_id, status_id) VALUES ("The White House", 1, 1);
