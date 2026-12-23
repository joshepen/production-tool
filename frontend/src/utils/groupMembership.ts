import type { Group } from '@/types/DatabaseTypes'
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
