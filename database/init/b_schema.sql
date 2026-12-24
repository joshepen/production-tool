USE pt;

CREATE TABLE IF NOT EXISTS principals (
    id INT PRIMARY KEY AUTO_INCREMENT
);

CREATE TABLE IF NOT EXISTS users (
    id INT PRIMARY KEY,
    first_name VARCHAR(50) NOT NULL,
    last_name VARCHAR(50) NOT NULL,
    hired_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
    FOREIGN KEY (id) REFERENCES principals(id)
);

CREATE TABLE IF NOT EXISTS user_groups (
    id INT PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    FOREIGN KEY (id) REFERENCES principals(id)
);

CREATE TABLE IF NOT EXISTS group_memberships (
    group_id INT NOT NULL,
    member_id INT NOT NULL,
    PRIMARY KEY (group_id, member_id),
    FOREIGN KEY (group_id) REFERENCES user_groups(id),
    FOREIGN KEY (member_id) REFERENCES principals(id),
    CHECK (group_id <> member_id)
);

-- Named capabilities checked by the backend. Filled at startup from the Perm enum in
-- backend/src/db/permissions.rs; do not edit by hand. The seed data inserts only the names
-- its grants need.
CREATE TABLE IF NOT EXISTS permissions (
    id INT PRIMARY KEY AUTO_INCREMENT,
    name VARCHAR(100) NOT NULL UNIQUE,
    description VARCHAR(255)
);

-- A permission granted to a user or group; group grants apply to every
-- member, including members of nested groups.
CREATE TABLE IF NOT EXISTS permission_grants (
    permission_id INT NOT NULL,
    principal_id INT NOT NULL,
    PRIMARY KEY (permission_id, principal_id),
    FOREIGN KEY (permission_id) REFERENCES permissions(id),
    FOREIGN KEY (principal_id) REFERENCES principals(id)
);

CREATE TABLE IF NOT EXISTS statuses (
	id INT PRIMARY KEY AUTO_INCREMENT,
	name VARCHAR(50) NOT NULL
);

CREATE TABLE IF NOT EXISTS work_centers (
	id INT PRIMARY KEY AUTO_INCREMENT,
	name VARCHAR(100) NOT NULL,
	description TEXT
);

-- Everything that is made or bought in. Only final products can be ordered.
-- `on_hand` is the stock. How much of it is allocated is the sum of
-- operation_parts.allocated.
CREATE TABLE IF NOT EXISTS parts (
	id INT PRIMARY KEY AUTO_INCREMENT,
	name VARCHAR(100) NOT NULL UNIQUE,
	description TEXT,
	is_final_product BOOLEAN DEFAULT FALSE NOT NULL,
	on_hand INT DEFAULT 0 NOT NULL,
	CHECK (on_hand >= 0)
);

-- How one unit of a part is made. A part without a blueprint is bought in.
CREATE TABLE IF NOT EXISTS blueprints (
	id INT PRIMARY KEY AUTO_INCREMENT,
	part_id INT NOT NULL UNIQUE,
	FOREIGN KEY (part_id) REFERENCES parts(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS blueprint_operations (
	blueprint_id INT NOT NULL,
	step_order INT NOT NULL,
	work_center_id INT NOT NULL,
	PRIMARY KEY (blueprint_id, step_order),
	FOREIGN KEY (blueprint_id) REFERENCES blueprints(id) ON DELETE CASCADE,
	FOREIGN KEY (work_center_id) REFERENCES work_centers(id)
);

-- The parts needed by a step of the blueprint. It can't start without them.
CREATE TABLE IF NOT EXISTS blueprint_parts (
	blueprint_id INT NOT NULL,
	step_order INT NOT NULL,
	part_id INT NOT NULL,
	quantity INT DEFAULT 1 NOT NULL,
	PRIMARY KEY (blueprint_id, step_order, part_id),
	FOREIGN KEY (blueprint_id, step_order) REFERENCES blueprint_operations(blueprint_id, step_order) ON DELETE CASCADE,
	FOREIGN KEY (part_id) REFERENCES parts(id),
	CHECK (quantity > 0)
);

CREATE TABLE IF NOT EXISTS product_orders (
	id INT PRIMARY KEY AUTO_INCREMENT,
	address VARCHAR(100) NOT NULL,
	part_id INT NOT NULL,
	FOREIGN KEY (part_id) REFERENCES parts(id),
	status_id INT DEFAULT 1 NOT NULL,
	FOREIGN KEY (status_id) REFERENCES statuses(id),
	created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Makes a quantity of one part: the ordered one, or one needed to make it.
CREATE TABLE IF NOT EXISTS work_orders (
	id INT PRIMARY KEY AUTO_INCREMENT,
	product_order_id INT NOT NULL,
	part_id INT NOT NULL,
	quantity INT DEFAULT 1 NOT NULL,
	status_id INT DEFAULT 1 NOT NULL,
	started_at TIMESTAMP NULL,
	completed_at TIMESTAMP NULL,
	UNIQUE (product_order_id, part_id),
	FOREIGN KEY (product_order_id) REFERENCES product_orders(id) ON DELETE CASCADE,
	FOREIGN KEY (part_id) REFERENCES parts(id),
	FOREIGN KEY (status_id) REFERENCES statuses(id),
	CHECK (quantity > 0)
);

-- The steps of a work order, copied from the blueprint when the work order is
-- created. The work order's status and times follow from these.
CREATE TABLE IF NOT EXISTS operations (
	id INT PRIMARY KEY AUTO_INCREMENT,
	work_order_id INT NOT NULL,
	step_order INT NOT NULL,
	work_center_id INT NOT NULL,
	status_id INT DEFAULT 1 NOT NULL,
	assignee_id INT NULL,
	started_at TIMESTAMP NULL,
	completed_at TIMESTAMP NULL,
	UNIQUE (work_order_id, step_order),
	FOREIGN KEY (work_order_id) REFERENCES work_orders(id) ON DELETE CASCADE,
	FOREIGN KEY (work_center_id) REFERENCES work_centers(id),
	FOREIGN KEY (status_id) REFERENCES statuses(id),
	FOREIGN KEY (assignee_id) REFERENCES users(id)
);

-- The parts an operation needs in total, copied from the blueprint when the
-- work order is created. `allocated` is how much of the stock is set aside for
-- the operation. Completing the operation takes the parts out of the stock and
-- sets `consumed`.
CREATE TABLE IF NOT EXISTS operation_parts (
	operation_id INT NOT NULL,
	part_id INT NOT NULL,
	quantity INT NOT NULL,
	allocated INT DEFAULT 0 NOT NULL,
	consumed BOOLEAN DEFAULT FALSE NOT NULL,
	PRIMARY KEY (operation_id, part_id),
	FOREIGN KEY (operation_id) REFERENCES operations(id) ON DELETE CASCADE,
	FOREIGN KEY (part_id) REFERENCES parts(id),
	CHECK (quantity > 0),
	CHECK (allocated BETWEEN 0 AND quantity)
);

-- Each needed part with the work order of the same product order making it (NULL
-- if it is bought in), whether it is ready to use, and text for "waiting on" lists.
CREATE OR REPLACE VIEW operation_part_status AS
SELECT op.operation_id, o.work_order_id, o.step_order, op.part_id, p.name AS part_name,
	op.quantity, op.allocated, op.consumed,
	maker.id AS made_by, s.name AS made_by_status,
	(op.consumed OR op.allocated >= op.quantity) AS ready,
	IF(maker.id IS NOT NULL AND s.name != 'Completed',
		p.name,
		CONCAT(p.name, ' (need ', op.quantity, ', allocated ', op.allocated, ')')) AS label
FROM operation_parts op
JOIN operations o ON o.id = op.operation_id
JOIN work_orders wo ON wo.id = o.work_order_id
JOIN parts p ON p.id = op.part_id
LEFT JOIN work_orders maker ON maker.product_order_id = wo.product_order_id AND maker.part_id = op.part_id
LEFT JOIN statuses s ON s.id = maker.status_id;
