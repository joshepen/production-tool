import type {
  EffectiveMember,
  Group,
  GroupEdge,
  InventoryItem,
  Me,
  Member,
  MyOperation,
  Part,
  Permission,
  PrettyOperation,
  PrettyPart,
  PrettyWorkOrder,
  ProductOrder,
  StoredBlueprint,
  User,
  Username,
  WorkCenter,
} from '@/types/DatabaseTypes'
import type { Ref } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { storeToRefs } from 'pinia'
import { computed } from 'vue'
import { useBackendApiStore } from '@/stores/backendApi'
import { useCurrentUserStore } from '@/stores/currentUser'

/** Ids and names of every user, for pickers. Needs no permission. */
export function useUserQuery () {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['users'],
    queryFn: async () => {
      const response = await backendApiStore.get('/users')
      return response.data as Omit<Username, 'name'>[]
    },
    select: data =>
      data.map(item => ({ ...item, name: `${item.first_name} ${item.last_name}` }) as Username),
  })
}

/** Users with HR details (hire date, groups). Needs hr.read, so it waits for `/me`. */
export function useHrUsersQuery () {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  return useQuery({
    queryKey: ['hr_users', userId],
    queryFn: async () => {
      const response = await backendApiStore.get('/pretty_users')
      return response.data as any[]
    },
    select: data =>
      data.map(
        item =>
          ({
            ...item,
            name: `${item.first_name} ${item.last_name}`,
            hired_at: new Date(item.hired_at),
          }) as User,
      ),
    enabled: useHasPermission(HR_READ),
  })
}

/** Groups with direct member counts. Needs hr.read. */
export function useHrGroupsQuery () {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  return useQuery({
    queryKey: ['hr_groups', userId],
    queryFn: async () => {
      const response = await backendApiStore.get('/pretty_groups')
      return response.data as Group[]
    },
    enabled: useHasPermission(HR_READ),
  })
}

/** Every part with its stock. Needs inventory.read. */
export function useInventoryQuery () {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  return useQuery({
    queryKey: ['inventory_items', userId],
    queryFn: async () => {
      const response = await backendApiStore.get('/inventory_items')
      return response.data as InventoryItem[]
    },
    enabled: useHasPermission(INVENTORY_READ),
  })
}

/** Ids and names only; open to everyone, for pickers. */
export function useGroupQuery () {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['groups'],
    queryFn: async () => {
      const response = await backendApiStore.get('/groups')
      return response.data as Group[]
    },
  })
}

export function useGroupEdgesQuery () {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  return useQuery({
    queryKey: ['group_edges', userId],
    queryFn: async () => {
      const response = await backendApiStore.get('/group_edges')
      return response.data as GroupEdge[]
    },
    enabled: useHasPermission(HR_READ),
  })
}

export function useGroupMembersQuery (groupId: number) {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  const canRead = useHasPermission(HR_READ)
  return useQuery({
    queryKey: ['group_members', groupId, userId],
    queryFn: async () => {
      const response = await backendApiStore.get(`/group/${groupId}/members`)
      return response.data as Member[]
    },
    enabled: computed(() => groupId > 0 && canRead.value),
  })
}

export function useGroupEffectiveMembersQuery (groupId: number) {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  const canRead = useHasPermission(HR_READ)
  return useQuery({
    queryKey: ['group_effective_members', groupId, userId],
    queryFn: async () => {
      const response = await backendApiStore.get(`/group/${groupId}/effective_members`)
      return response.data as EffectiveMember[]
    },
    enabled: computed(() => groupId > 0 && canRead.value),
  })
}

/** Groups the principal (user or group) is directly in. */
export function usePrincipalGroupsQuery (principalId: number) {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  const canRead = useHasPermission(HR_READ)
  return useQuery({
    queryKey: ['principal_groups', principalId, userId],
    queryFn: async () => {
      const response = await backendApiStore.get(`/principal/${principalId}/groups`)
      return response.data as Group[]
    },
    enabled: computed(() => principalId > 0 && canRead.value),
  })
}

/** Groups the principal is in directly or through nested groups. */
export function usePrincipalEffectiveGroupsQuery (principalId: number) {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  const canRead = useHasPermission(HR_READ)
  return useQuery({
    queryKey: ['principal_effective_groups', principalId, userId],
    queryFn: async () => {
      const response = await backendApiStore.get(`/principal/${principalId}/effective_groups`)
      return response.data as Group[]
    },
    enabled: computed(() => principalId > 0 && canRead.value),
  })
}

// Permission names the UI checks; they must match `Perm::name()` in the backend.
export const PERMISSIONS_MANAGE = 'permissions.manage'
export const HR_READ = 'hr.read'
export const HR_WRITE = 'hr.write'
export const INVENTORY_READ = 'inventory.read'
export const INVENTORY_WRITE = 'inventory.write'
export const PARTS_READ = 'parts.read'
export const PARTS_WRITE = 'parts.write'
export const OPERATIONS_READ = 'operations.read'
export const OPERATIONS_WRITE = 'operations.write'

/** Whether the selected user holds `name` (false until `/me` loads). The backend still checks. */
export function useHasPermission (name: string) {
  const meQuery = useMeQuery()
  return computed(() => meQuery.data.value?.permissions.includes(name) ?? false)
}

/** The selected user and their effective permissions; disabled until a user is selected. */
export function useMeQuery () {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  return useQuery({
    queryKey: ['me', userId],
    queryFn: async () => {
      const response = await backendApiStore.get('/me')
      return response.data as Me
    },
    enabled: computed(() => userId.value !== null),
  })
}

/** Every permission with its direct grants. Needs permissions.manage. */
export function usePermissionsQuery () {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  return useQuery({
    queryKey: ['permissions', userId],
    queryFn: async () => {
      const response = await backendApiStore.get('/permissions')
      return response.data as Permission[]
    },
    enabled: useHasPermission(PERMISSIONS_MANAGE),
  })
}

/** The parts that can be ordered. Shares its cache with usePartQuery. */
export function useFinalProductQuery () {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['parts'],
    queryFn: async () => {
      const response = await backendApiStore.get('/parts')
      return response.data as Part[]
    },
    select: parts => parts.filter(part => part.is_final_product),
  })
}

/** Product orders. Needs operations.read. */
export function useProductOrderQuery () {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  return useQuery({
    queryKey: ['product_orders', userId],
    queryFn: async () => {
      const response = await backendApiStore.get('/pretty_product_orders')
      return response.data
    },
    select: (data: any[]) =>
      data.map(
        item =>
          ({
            ...item,
            created_at: new Date(item.created_at),
          }) as ProductOrder,
      ),
    enabled: useHasPermission(OPERATIONS_READ),
  })
}

/** Open to everyone, for pickers. */
export function useStatusQuery () {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['statuses'],
    queryFn: async () => {
      const response = await backendApiStore.get('/statuses')
      return response.data
    },
  })
}

/** Ids and names only; open to everyone, for pickers and the blueprint editor. */
export function useWorkCenterQuery () {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['work_centers'],
    queryFn: async () => {
      const response = await backendApiStore.get('/work_centers')
      return response.data
    },
  })
}

/** Work centers with their descriptions. Needs operations.read. */
export function usePrettyWorkCenterQuery () {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  return useQuery<WorkCenter[]>({
    queryKey: ['pretty_work_centers', userId],
    queryFn: async () => {
      const response = await backendApiStore.get('/pretty_work_centers')
      return response.data
    },
    enabled: useHasPermission(OPERATIONS_READ),
  })
}

/** Turns the timestamps the backend sends as strings into dates. */
function withDates<T> (item: any): T {
  return {
    ...item,
    started_at: item.started_at ? new Date(item.started_at) : undefined,
    completed_at: item.completed_at ? new Date(item.completed_at) : undefined,
  } as T
}

/** The work orders of a product order, or every work order when the id is 0. Needs operations.read. */
export function useWorkOrdersQuery (productOrderId: Ref<number>) {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  return useQuery({
    queryKey: ['work_orders', productOrderId, userId],
    queryFn: async () => {
      const response = await backendApiStore.get(`/pretty_work_orders?product_order_id=${productOrderId.value}`)
      return response.data
    },
    select: (data: any[]) => data.map(item => withDates<PrettyWorkOrder>(item)),
    enabled: useHasPermission(OPERATIONS_READ),
  })
}

/** The operations of every work order. Needs operations.read. */
export function useAllOperationsQuery () {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  return useQuery({
    queryKey: ['operations', 'all', userId],
    queryFn: async () => {
      const response = await backendApiStore.get('/pretty_operations?work_order_id=0')
      return response.data
    },
    select: (data: any[]) => data.map(item => withDates<PrettyOperation>(item)),
    enabled: useHasPermission(OPERATIONS_READ),
  })
}

/** The operations assigned to the selected user. Needs no permission. */
export function useMyOperationsQuery () {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  return useQuery({
    queryKey: ['operations', 'mine', userId],
    queryFn: async () => {
      const response = await backendApiStore.get('/my_operations')
      return response.data
    },
    select: (data: any[]) => data.map(item => withDates<MyOperation>(item)),
    enabled: computed(() => userId.value !== null),
  })
}

/** Names and final-product flags only; open to everyone, for pickers. */
export function usePartQuery () {
  const backendApiStore = useBackendApiStore()
  return useQuery<Part[]>({
    queryKey: ['parts'],
    queryFn: async () => {
      const response = await backendApiStore.get('/parts')
      return response.data
    },
  })
}

/** Parts with their needed parts and operations. Needs parts.read. */
export function usePrettyPartQuery () {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  return useQuery<PrettyPart[]>({
    queryKey: ['pretty_parts', userId],
    queryFn: async () => {
      const response = await backendApiStore.get('/pretty_parts')
      return response.data
    },
    enabled: useHasPermission(PARTS_READ),
  })
}

/** All blueprints. Needs parts.read. */
export function useBlueprintQuery () {
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  return useQuery<StoredBlueprint[]>({
    queryKey: ['blueprints', userId],
    queryFn: async () => {
      const response = await backendApiStore.get('/blueprints')
      return response.data
    },
    enabled: useHasPermission(PARTS_READ),
  })
}
