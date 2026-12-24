<script setup lang="ts">
  // Two-pane groups page: a searchable group tree (or flat list) on the left,
  // the selected group's detail (from the /groups/:id route) on the right.
  import type { Group } from '@/types/DatabaseTypes'
  import { storeToRefs } from 'pinia'
  import { computed, provide, reactive, ref, watch } from 'vue'
  import { useRoute, useRouter } from 'vue-router'
  import CreateGroupDialog from '@/pages/groups/CreateGroupDialog.vue'
  import GroupDetail from '@/pages/groups/GroupDetail.vue'
  import { groupTreeKey } from '@/pages/groups/groupTree'
  import GroupTreeNode from '@/pages/groups/GroupTreeNode.vue'
  import { HR_READ, HR_WRITE, useGroupEdgesQuery, useHasPermission, useHrGroupsQuery } from '@/queries/DatabaseQueries'
  import { useCurrentUserStore } from '@/stores/currentUser'

  const route = useRoute()
  const router = useRouter()
  const groupQuery = useHrGroupsQuery()
  const canRead = useHasPermission(HR_READ)
  const canWrite = useHasPermission(HR_WRITE)
  const { userId } = storeToRefs(useCurrentUserStore())
  const edgesQuery = useGroupEdgesQuery()

  const selectedId = computed(() => Number(route.params.id) || 0)
  const search = ref('')
  const creating = ref(false)
  const view = ref<'tree' | 'list'>('tree')

  const term = computed(() => search.value.trim().toLowerCase())

  function byName (a: Group, b: Group) {
    return a.name.localeCompare(b.name)
  }

  const sortedGroups = computed(() => {
    const all = [...(groupQuery.data.value ?? [])]
    // eslint-disable-next-line unicorn/no-array-sort -- sorts a fresh array; lib target predates toSorted
    return all.sort(byName)
  })

  // Flat list view
  const listGroups = computed(() =>
    sortedGroups.value.filter(g => !term.value || g.name.toLowerCase().includes(term.value)),
  )

  // Tree view: parent/child maps built from the group-to-group edges.
  // Lists come out sorted by name because sortedGroups is iterated in order.
  const children = computed(() => {
    const parentIdsOf = new Map<number, Set<number>>()
    for (const e of edgesQuery.data.value ?? []) {
      const set = parentIdsOf.get(e.member_id) ?? new Set<number>()
      set.add(e.group_id)
      parentIdsOf.set(e.member_id, set)
    }
    const kids = new Map<number, Group[]>()
    const parents = new Map<number, Group[]>()
    const byId = new Map(sortedGroups.value.map(g => [g.id, g]))
    for (const g of sortedGroups.value) {
      for (const pid of parentIdsOf.get(g.id) ?? []) {
        const parent = byId.get(pid)
        if (!parent) {
          continue
        }
        kids.set(pid, [...(kids.get(pid) ?? []), g])
        parents.set(g.id, [...(parents.get(g.id) ?? []), parent])
      }
    }
    for (const list of parents.values()) {
      list.sort(byName)
    }
    return { kids, parents }
  })

  const childMap = computed(() => children.value.kids)
  const parentMap = computed(() => children.value.parents)

  // Groups with no parent group. Anything not reachable from those (only possible
  // with a cycle, which the backend rejects) is shown as a root so it is never hidden.
  const roots = computed(() => {
    const result = sortedGroups.value.filter(g => !parentMap.value.has(g.id))
    const reached = new Set<number>()
    const stack = result.map(g => g.id)
    while (stack.length > 0) {
      const id = stack.pop()!
      if (reached.has(id)) {
        continue
      }
      reached.add(id)
      for (const c of childMap.value.get(id) ?? []) {
        stack.push(c.id)
      }
    }
    return [...result, ...sortedGroups.value.filter(g => !reached.has(g.id))]
  })

  // While searching: matches plus every ancestor of a match
  function ancestorsOf (ids: Iterable<number>) {
    const found = new Set<number>()
    const stack = [...ids]
    while (stack.length > 0) {
      for (const p of parentMap.value.get(stack.pop()!) ?? []) {
        if (!found.has(p.id)) {
          found.add(p.id)
          stack.push(p.id)
        }
      }
    }
    return found
  }

  const forceOpen = computed(() => {
    if (!term.value) {
      return null
    }
    return ancestorsOf(listGroups.value.map(g => g.id))
  })

  const visible = computed(() => {
    if (!forceOpen.value) {
      return null
    }
    return new Set([...listGroups.value.map(g => g.id), ...forceOpen.value])
  })

  const visibleRoots = computed(() => roots.value.filter(g => !visible.value || visible.value.has(g.id)))

  const expanded = reactive(new Set<string>())

  provide(groupTreeKey, {
    children: childMap,
    parents: parentMap,
    selectedId,
    visible,
    forceOpen,
    isExpanded: path => expanded.has(path),
    toggle: path => {
      if (!expanded.delete(path)) {
        expanded.add(path)
      }
    },
  })

  // Expand every path leading to the selected group, so following a link
  // (e.g. a "Member of" chip) reveals it in the tree
  function revealSelected () {
    const target = selectedId.value
    if (!target) {
      return
    }
    const onPath = ancestorsOf([target])
    function walk (id: number, path: string) {
      expanded.add(path)
      for (const c of childMap.value.get(id) ?? []) {
        // Ancestor sets of an acyclic graph never contain the target, so this terminates
        if (onPath.has(c.id)) {
          walk(c.id, `${path}/${c.id}`)
        }
      }
    }
    for (const r of roots.value) {
      if (onPath.has(r.id)) {
        walk(r.id, String(r.id))
      }
    }
  }

  watch([selectedId, childMap], revealSelected, { immediate: true })

  function onCreated (id: number) {
    router.push(`/groups/${id}`)
  }
</script>

<template>
  <div :style="{ display: 'flex', flexDirection: 'column', height: '100%' }">
    <h1 :style="{ margin: '10px 10px 4px' }">Groups</h1>

    <v-divider />

    <v-alert
      v-if="!canRead"
      class="ma-4"
      density="compact"
      type="info"
      variant="tonal"
    >
      {{ userId === null ? 'Select a user who' : 'You' }} needs the {{ HR_READ }} permission to view groups.
    </v-alert>

    <div v-else :style="{ display: 'flex', flex: 1, minHeight: 0 }">
      <div class="border-e" :style="{ width: '300px', flexShrink: 0, display: 'flex', flexDirection: 'column' }">
        <div class="d-flex align-center ga-2 pa-2">
          <v-text-field
            v-model="search"
            clearable
            density="compact"
            hide-details
            placeholder="Search"
            prepend-inner-icon="mdi-magnify"
            variant="outlined"
          />

          <v-btn
            v-if="canWrite"
            color="indigo-lighten-1"
            icon="mdi-plus"
            rounded="lg"
            size="small"
            title="New group"
            @click="creating = true"
          />
        </div>

        <div class="d-flex justify-end px-2 pb-2">
          <v-btn-toggle
            v-model="view"
            density="compact"
            mandatory
            variant="outlined"
          >
            <v-btn size="small" title="Tree" value="tree"><v-icon icon="mdi-file-tree" /></v-btn>
            <v-btn size="small" title="List" value="list"><v-icon icon="mdi-format-list-bulleted" /></v-btn>
          </v-btn-toggle>
        </div>

        <v-divider />

        <v-list density="compact" :style="{ overflowY: 'auto', flex: 1 }">
          <template v-if="view === 'tree'">
            <GroupTreeNode
              v-for="group in visibleRoots"
              :key="group.id"
              :depth="0"
              :group="group"
              :parent-id="0"
              :path="String(group.id)"
            />
          </template>

          <template v-else>
            <v-list-item
              v-for="group in listGroups"
              :key="group.id"
              :active="group.id === selectedId"
              color="indigo-lighten-1"
              prepend-icon="mdi-account-group"
              :title="group.name"
              :to="`/groups/${group.id}`"
            >
              <template #append>
                <v-chip size="x-small" :title="`${group.member_count ?? 0} direct members`">
                  {{ group.member_count ?? 0 }}
                </v-chip>
              </template>
            </v-list-item>
          </template>

          <v-list-item v-if="groupQuery.isSuccess.value && listGroups.length === 0" subtitle="No groups" />
        </v-list>
      </div>

      <div :style="{ flex: 1, minWidth: 0, overflowY: 'auto' }">
        <v-alert
          v-if="!canWrite"
          class="ma-2"
          density="compact"
          type="info"
          variant="tonal"
        >
          Read only: changing groups and their members needs the {{ HR_WRITE }} permission.
        </v-alert>

        <GroupDetail v-if="selectedId" :key="selectedId" :group-id="selectedId" />

        <div v-else class="d-flex align-center justify-center fill-height text-medium-emphasis">
          Select a group to view and edit its members.
        </div>
      </div>
    </div>

    <CreateGroupDialog v-model="creating" @created="onCreated" />
  </div>
</template>
