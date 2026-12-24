/** What `/users` gives: enough to pick a user by name. */
export interface Username {
  id: number
  first_name: string
  last_name: string
  name: string
}

export interface User {
  id: number
  first_name: string
  last_name: string
  hired_at: Date
  groups?: string
}

export interface Group {
  id: number
  name: string
  /** Direct member count; only set by GET /groups */
  member_count?: number
}

/** Group-in-group membership: parent `group_id` directly contains group `member_id` */
export interface GroupEdge {
  group_id: number
  member_id: number
}

export interface Member {
  id: number
  kind: 'user' | 'group'
  name: string
}

export interface EffectiveMember extends Member {
  /** The group contains this member directly */
  direct: boolean
  /** Comma-separated names of the nested groups that contain this member */
  via: string | null
}

/** A principal (user or group) holding a permission directly */
export interface PermissionGrant {
  principal_id: number
  kind: 'user' | 'group'
  name: string
}

export interface Permission {
  id: number
  name: string
  description: string
  grants: PermissionGrant[]
}

/** GET /me: the selected user and their effective permission names */
export interface Me {
  id: number
  first_name: string
  last_name: string
  permissions: string[]
}

export interface ProductOrder {
  id: number
  address: string
  /** The ordered part, which is a final product. */
  part_id: number
  status_id: number
  created_at: Date
}

export interface WorkCenter {
  id: number
  name: string
  description?: string
}

export interface Part {
  id: number
  name: string
  /** Only final products can be ordered. */
  is_final_product: boolean
}

/** A part in the parts list, with its blueprint as text. */
export interface PrettyPart extends Part {
  description?: string | null
  work_centers: string
  needed_parts: string
}

export interface BlueprintPart {
  /** The step it is used at, counted from 1. */
  step_order: number
  part_id: number
  quantity: number
}

/** How one part is made: its operations in order, and the parts each of them uses. */
export interface Blueprint {
  parts: BlueprintPart[]
  work_center_ids: number[]
}

/** A saved blueprint. A part without one is bought in. */
export interface StoredBlueprint extends Blueprint {
  part_id: number
}

export interface PrettyWorkOrder {
  id: number
  product_order_id: number
  product_order_address: string
  product_name: string
  /** The part this work order makes. */
  part_id: number
  item_name: string
  quantity: number
  /** The parts its next operation is short of, or '' when nothing is missing. */
  waiting_on: string
  status_id: number
  status_name: string
  operation_count: number
  completed_operations: number
  started_at?: Date
  completed_at?: Date
}

export interface PrettyOperation {
  id: number
  work_order_id: number
  /** The part the work order makes. */
  item_name: string
  step_order: number
  work_center_id: number
  work_center_name: string
  status_id: number
  status_name: string
  assignee_id?: number
  assignee_name?: string
  started_at?: Date
  completed_at?: Date
  /** The parts it is short of, or '' when nothing is missing. */
  waiting_on: string
  /** How many earlier operations of the work order are unfinished. */
  unfinished_earlier: number
}

/** An operation assigned to the selected user. */
export interface MyOperation {
  id: number
  work_order_id: number
  /** The part the work order makes. */
  item_name: string
  step_order: number
  work_center_name: string
  status_name: string
  started_at?: Date
  completed_at?: Date
  /** The parts it is short of, or '' when nothing is missing. */
  waiting_on: string
  /** How many earlier operations of the work order are unfinished. */
  unfinished_earlier: number
}

/** The stock of one part. */
export interface InventoryItem {
  /** The part's id. */
  id: number
  part_name: string
  description?: string | null
  /** On hand, including what is allocated. */
  quantity: number
  /** Set aside for operations that aren't completed yet. */
  allocated: number
}
