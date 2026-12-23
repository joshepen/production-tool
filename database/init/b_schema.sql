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
-- backend/src/db/permissions.rs; do not edit by hand.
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

CREATE TABLE IF NOT EXISTS products (
	id INT PRIMARY KEY AUTO_INCREMENT,
	name VARCHAR(100) NOT NULL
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

CREATE TABLE IF NOT EXISTS product_work_centers (
	product_id INT,
	step_order INT,
	work_center_id INT NOT NULL,
	PRIMARY KEY (product_id, step_order),
	FOREIGN KEY (product_id) REFERENCES products(id),
	FOREIGN KEY (work_center_id) REFERENCES work_centers(id)
);

CREATE TABLE IF NOT EXISTS product_orders (
	id INT PRIMARY KEY AUTO_INCREMENT,
	address VARCHAR(100) NOT NULL,
	product_id INT NOT NULL,
	FOREIGN KEY (product_id) REFERENCES products(id),
	status_id INT DEFAULT 1 NOT NULL,
	FOREIGN KEY (status_id) REFERENCES statuses(id),
	created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL
);

CREATE TABLE IF NOT EXISTS work_orders (
	id INT PRIMARY KEY AUTO_INCREMENT,
	product_order_id INT NOT NULL,
	step_order INT NOT NULL,
	status_id INT DEFAULT 1 NOT NULL,
	assignee_id INT NULL,
	started_at TIMESTAMP NULL,
	completed_at TIMESTAMP NULL,
	FOREIGN KEY (product_order_id) REFERENCES product_orders(id) ON DELETE CASCADE,
	FOREIGN KEY (status_id) REFERENCES statuses(id),
	FOREIGN KEY (assignee_id) REFERENCES users(id)
);
