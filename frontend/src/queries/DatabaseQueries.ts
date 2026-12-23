import type {
  EffectiveMember,
  Member,
  PrettyWorkOrder,
  ProductOrder,
  ProductWorkCenter,
  User,
  Group,
  GroupEdge,
  WorkCenter,
} from '@/types/DatabaseTypes'
import { useQuery } from '@tanstack/vue-query'
import { useBackendApiStore } from '@/stores/backendApi'

export function useUserQuery() {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['users'],
    queryFn: async () => {
      const response = await backendApiStore.get('/pretty_users')
      return response.data
    },
    select: (data: any[]) =>
      data.map(
        (item) =>
          ({
            ...item,
            name: `${item.first_name} ${item.last_name}`,
            hired_at: new Date(item.hired_at),
          }) as User,
      ),
  })
}

export function useGroupQuery() {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['groups'],
    queryFn: async () => {
      const response = await backendApiStore.get('/groups')
      return response.data as Group[]
    },
  })
}

export function useGroupEdgesQuery() {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['group_edges'],
    queryFn: async () => {
      const response = await backendApiStore.get('/group_edges')
      return response.data as GroupEdge[]
    },
  })
}

export function useGroupMembersQuery(groupId: number) {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['group_members', groupId],
    queryFn: async () => {
      const response = await backendApiStore.get(`/group/${groupId}/members`)
      return response.data as Member[]
    },
    enabled: groupId > 0,
  })
}

export function useGroupEffectiveMembersQuery(groupId: number) {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['group_effective_members', groupId],
    queryFn: async () => {
      const response = await backendApiStore.get(`/group/${groupId}/effective_members`)
      return response.data as EffectiveMember[]
    },
    enabled: groupId > 0,
  })
}

/** Groups the principal (user or group) is directly in. */
export function usePrincipalGroupsQuery(principalId: number) {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['principal_groups', principalId],
    queryFn: async () => {
      const response = await backendApiStore.get(`/principal/${principalId}/groups`)
      return response.data as Group[]
    },
    enabled: principalId > 0,
  })
}

/** Groups the principal is in directly or through nested groups. */
export function usePrincipalEffectiveGroupsQuery(principalId: number) {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['principal_effective_groups', principalId],
    queryFn: async () => {
      const response = await backendApiStore.get(`/principal/${principalId}/effective_groups`)
      return response.data as Group[]
    },
    enabled: principalId > 0,
  })
}

export function useProductQuery() {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['products'],
    queryFn: async () => {
      const response = await backendApiStore.get('/products')
      return response.data
    },
  })
}

export function usePrettyProductQuery() {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['pretty_products'],
    queryFn: async () => {
      const response = await backendApiStore.get('/pretty_products')
      return response.data
    },
  })
}

export function useProductOrderQuery() {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['product_orders'],
    queryFn: async () => {
      const response = await backendApiStore.get('/pretty_product_orders')
      return response.data
    },
    select: (data: any[]) =>
      data.map(
        (item) =>
          ({
            ...item,
            created_at: new Date(item.created_at),
          }) as ProductOrder,
      ),
  })
}

export function useStatusQuery() {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['statuses'],
    queryFn: async () => {
      const response = await backendApiStore.get('/statuses')
      return response.data
    },
  })
}

export function useWorkCenterQuery() {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['work_centers'],
    queryFn: async () => {
      const response = await backendApiStore.get('/work_centers')
      return response.data
    },
  })
}

export function useWorkOrderQuery(productOrderId: number) {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['work_orders', productOrderId],
    queryFn: async () => {
      const response = await backendApiStore.get(`/pretty_work_orders?product_order_id=${productOrderId}`)
      return response.data
    },
    select: (data: any[]) =>
      data.map(
        (item) =>
          ({
            ...item,
            started_at: item.started_at ? new Date(item.started_at) : undefined,
            completed_at: item.completed_at ? new Date(item.completed_at) : undefined,
          }) as PrettyWorkOrder,
      ),
    enabled: productOrderId > 0,
  })
}

export function useProductWorkCenterQuery(productId: number) {
  const backendApiStore = useBackendApiStore()
  return useQuery({
    queryKey: ['product_work_centers', productId],
    queryFn: async () => {
      const response = await backendApiStore.get(`/product_work_centers/${productId}`)
      return response.data
    },
    select: (data: any[]) =>
      data.map(
        (item) =>
          ({
            ...item,
          }) as ProductWorkCenter,
      ),
    enabled: productId > 0,
  })
}