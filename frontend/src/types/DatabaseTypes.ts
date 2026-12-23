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

export interface Product {
  id: number
  name: string
}

export interface PrettyProduct {
  id: number
  name: string
  work_centers: string
}

export interface ProductOrder {
  id: number
  address: string
  product_id: number
  status_id: number
  created_at: Date
}

export interface WorkCenter {
  id: number
  name: string
  description?: string
}

export interface ProductWorkCenter {
  product_id: number
  step_order: number
  work_center_id: number
  work_center_name: string
}

export interface WorkOrder {
  id: number
  product_order_id: number
  work_center_id: number
  step_order: number
  status_id: number
  started_at?: Date
  completed_at?: Date
}

export interface PrettyWorkOrder {
  id: number
  product_order_id: number
  product_order_address: string
  work_center_id: number
  work_center_name: string
  step_order: number
  status_id: number
  status_name: string
  assignee_id?: number
  assignee_name?: string
  started_at?: Date
  completed_at?: Date
}
