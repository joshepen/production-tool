// Shared state for the Groups page tree view, provided by Groups.vue and
// injected by each recursive GroupTreeNode.
import type { Group } from '@/types/DatabaseTypes'
import type { ComputedRef, InjectionKey } from 'vue'

export interface GroupTree {
  /** Child groups of each group, sorted by name */
  children: ComputedRef<Map<number, Group[]>>
  /** Parent groups of each group, sorted by name */
  parents: ComputedRef<Map<number, Group[]>>
  selectedId: ComputedRef<number>
  /** While searching: groups to show (matches plus their ancestors); null when not searching */
  visible: ComputedRef<Set<number> | null>
  /** While searching: groups forced open because a descendant matches */
  forceOpen: ComputedRef<Set<number> | null>
  /** Expanded nodes, keyed by path ("1/5/7") since a group can appear under several parents */
  isExpanded: (path: string) => boolean
  toggle: (path: string) => void
}

export const groupTreeKey: InjectionKey<GroupTree> = Symbol('groupTree')
