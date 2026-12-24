import type { Group } from '@/types/DatabaseTypes'
import type { QueryClient } from '@tanstack/vue-query'
import { useBackendApiStore } from '@/stores/backendApi'

/** Ids of the groups the principal (user or group) is directly in. */
export async function getDirectGroupIds (principalId: number): Promise<number[]> {
  const backendApiStore = useBackendApiStore()
  const res = await backendApiStore.get(`/principal/${principalId}/groups`)
  return (res.data as Group[]).map(g => g.id)
}

/**
 * Make the principal a direct member of exactly `wanted` groups, adding and
 * removing memberships relative to `current`. Errors (e.g. a 409 cycle) are
 * shown by the backendApi interceptor; the first one is rethrown.
 */
export async function setDirectGroups (principalId: number, current: number[], wanted: number[]) {
  const backendApiStore = useBackendApiStore()
  const toAdd = wanted.filter(id => !current.includes(id))
  const toRemove = current.filter(id => !wanted.includes(id))
  const results = await Promise.allSettled([
    ...toAdd.map(groupId => backendApiStore.post(`/group/${groupId}/member`, { member_id: principalId })),
    ...toRemove.map(groupId => backendApiStore._delete(`/group/${groupId}/member/${principalId}`)),
  ])
  const failed = results.find(r => r.status === 'rejected')
  if (failed) {
    throw failed.reason
  }
}

/** Refresh every query that depends on group membership. */
export function invalidateMembershipQueries (queryClient: QueryClient) {
  for (const key of [
    'groups',
    'group_edges',
    'group_members',
    'group_effective_members',
    'principal_groups',
    'principal_effective_groups',
    'users',
    'hr_users',
    'hr_groups',
    'me',
    'permissions',
  ]) {
    queryClient.invalidateQueries({ queryKey: [key] })
  }
}

/** Groups before users, then by name. */
export function sortMembers<T extends { kind: 'user' | 'group', name: string }> (members: T[]): T[] {
  // eslint-disable-next-line unicorn/no-array-sort -- sorts a copy; lib target predates toSorted
  return [...members].sort((a, b) => {
    if (a.kind !== b.kind) {
      return a.kind === 'group' ? -1 : 1
    }
    return a.name.localeCompare(b.name)
  })
}
