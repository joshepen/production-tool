import type {
  EffectiveMember,
  Group,
  GroupEdge,
  Me,
  Member,
  Permission,
  PrettyWorkOrder,
  ProductOrder,
  ProductWorkCenter,
  User,
  Username,
  WorkCenter,
} from '@/types/DatabaseTypes'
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

export function usePermissionsQuery () {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['permissions'],
    queryFn: async () => {
      const response = await backendApiStore.get('/permissions')
      return response.data as Permission[]
    },
  })
}

export function useProductQuery () {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['products'],
    queryFn: async () => {
      const response = await backendApiStore.get('/products')
      return response.data
    },
  })
}

export function usePrettyProductQuery () {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['pretty_products'],
    queryFn: async () => {
      const response = await backendApiStore.get('/pretty_products')
      return response.data
    },
  })
}

export function useProductOrderQuery () {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['product_orders'],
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
  })
}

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

export function useWorkOrderQuery (productOrderId: number) {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['work_orders', productOrderId],
    queryFn: async () => {
      const response = await backendApiStore.get(`/pretty_work_orders?product_order_id=${productOrderId}`)
      return response.data
    },
    select: (data: any[]) =>
      data.map(
        item =>
          ({
            ...item,
            started_at: item.started_at ? new Date(item.started_at) : undefined,
            completed_at: item.completed_at ? new Date(item.completed_at) : undefined,
          }) as PrettyWorkOrder,
      ),
    enabled: productOrderId > 0,
  })
}

export function useProductWorkCenterQuery (productId: number) {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['product_work_centers', productId],
    queryFn: async () => {
      const response = await backendApiStore.get(`/product_work_centers/${productId}`)
      return response.data
    },
    select: (data: any[]) =>
      data.map(
        item =>
          ({
            ...item,
          }) as ProductWorkCenter,
      ),
    enabled: productId > 0,
  })
}
