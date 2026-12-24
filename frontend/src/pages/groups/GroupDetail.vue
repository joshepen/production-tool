<script setup lang="ts">
  // Detail pane for one group: rename, delete, parent groups ("Member of"),
  // and members, shown either as the direct list (editable, with expandable
  // subgroups) or as the flattened effective list (read-only).
  import type { Member } from '@/types/DatabaseTypes'
  import { useQueryClient } from '@tanstack/vue-query'
  import { computed, nextTick, ref } from 'vue'
  import { useRouter } from 'vue-router'
  import NestedMembers from '@/pages/groups/NestedMembers.vue'
  import {
    HR_WRITE,
    useGroupEffectiveMembersQuery,
    useGroupMembersQuery,
    useGroupQuery,
    useHasPermission,
    usePrincipalEffectiveGroupsQuery,
    usePrincipalGroupsQuery,
    useUserQuery,
  } from '@/queries/DatabaseQueries'
  import { useBackendApiStore } from '@/stores/backendApi'
  import { useStatusMessageStore } from '@/stores/statusMessage'
  import { invalidateMembershipQueries, sortMembers } from '@/utils/groupMembership'

  const props = defineProps<{ groupId: number }>()

  const router = useRouter()
  const queryClient = useQueryClient()
  const backendApiStore = useBackendApiStore()
  const messageStore = useStatusMessageStore()

  const groupQuery = useGroupQuery()
  const canWrite = useHasPermission(HR_WRITE)
  const userQuery = useUserQuery()
  const membersQuery = useGroupMembersQuery(props.groupId)
  const effectiveMembersQuery = useGroupEffectiveMembersQuery(props.groupId)
  const parentsQuery = usePrincipalGroupsQuery(props.groupId)
  const ancestorsQuery = usePrincipalEffectiveGroupsQuery(props.groupId)

  const group = computed(() => groupQuery.data.value?.find(g => g.id === props.groupId))
  const members = computed(() => sortMembers(membersQuery.data.value ?? []))
  const effectiveMembers = computed(() => sortMembers(effectiveMembersQuery.data.value ?? []))
  // eslint-disable-next-line unicorn/no-array-sort -- sorts a copy; lib target predates toSorted
  const parents = computed(() => [...(parentsQuery.data.value ?? [])].sort((a, b) => a.name.localeCompare(b.name)))

  const mode = ref<'direct' | 'effective'>('direct')

  // ---- Rename ----------------------------------------------------------------
  const editingName = ref(false)
  const nameDraft = ref('')
  const nameField = ref<{ focus: () => void } | null>(null)

  async function startRename () {
    nameDraft.value = group.value?.name ?? ''
    editingName.value = true
    await nextTick()
    nameField.value?.focus()
  }

  async function saveRename () {
    if (!editingName.value) {
      return
    }
    editingName.value = false
    const name = nameDraft.value.trim()
    if (!name || name === group.value?.name) {
      return
    }
    await backendApiStore.put(`/group/${props.groupId}`, { name })
    invalidateMembershipQueries(queryClient)
  }

  function cancelRename () {
    editingName.value = false
  }

  // ---- Delete ----------------------------------------------------------------
  const confirmDelete = ref(false)

  async function deleteGroup () {
    confirmDelete.value = false
    await backendApiStore._delete(`/group/${props.groupId}`)
    messageStore.displayMessage('Deleted group', 'success')
    invalidateMembershipQueries(queryClient)
    router.push('/groups')
  }

  // ---- Parents ("Member of") -------------------------------------------------
  const parentMenu = ref(false)

  // A group can't join itself, a group it's already in, or one of its own
  // descendants (that would be a cycle).
  const parentCandidates = computed(() => {
    const excluded = new Set<number>([props.groupId, ...parents.value.map(g => g.id)])
    for (const m of effectiveMembersQuery.data.value ?? []) {
      if (m.kind === 'group') {
        excluded.add(m.id)
      }
    }
    return (groupQuery.data.value ?? []).filter(g => !excluded.has(g.id))
  })

  async function addParent (parentId: number | null) {
    if (!parentId) {
      return
    }
    parentMenu.value = false
    try {
      await backendApiStore.post(`/group/${parentId}/member`, { member_id: props.groupId })
    } finally {
      invalidateMembershipQueries(queryClient)
    }
  }

  async function removeParent (parentId: number) {
    try {
      await backendApiStore._delete(`/group/${parentId}/member/${props.groupId}`)
    } finally {
      invalidateMembershipQueries(queryClient)
    }
  }

  // ---- Direct members --------------------------------------------------------
  const toAdd = ref<number[]>([])
  const adding = ref(false)
  const expanded = ref(new Set<number>())

  // Users and groups that could be added: not this group, not already a direct
  // member, and not a group this one is (transitively) inside of.
  const memberCandidates = computed<Member[]>(() => {
    const excluded = new Set<number>([props.groupId, ...members.value.map(m => m.id)])
    for (const g of ancestorsQuery.data.value ?? []) {
      excluded.add(g.id)
    }
    const groups: Member[] = (groupQuery.data.value ?? []).map(g => ({ id: g.id, kind: 'group', name: g.name }))
    const users: Member[] = (userQuery.data.value ?? []).map(u => ({
      id: u.id,
      kind: 'user',
      name: `${u.first_name} ${u.last_name}`,
    }))
    return sortMembers([...groups, ...users].filter(m => !excluded.has(m.id)))
  })

  async function addMembers () {
    if (toAdd.value.length === 0) {
      return
    }
    adding.value = true
    const results = await Promise.allSettled(
      toAdd.value.map(id => backendApiStore.post(`/group/${props.groupId}/member`, { member_id: id })),
    )
    adding.value = false
    const failed = results.filter(r => r.status === 'rejected').length
    if (!failed) {
      messageStore.displayMessage(`Added ${results.length} member${results.length === 1 ? '' : 's'}`, 'success')
    }
    toAdd.value = []
    invalidateMembershipQueries(queryClient)
  }

  async function removeMember (memberId: number) {
    try {
      await backendApiStore._delete(`/group/${props.groupId}/member/${memberId}`)
    } finally {
      expanded.value.delete(memberId)
      invalidateMembershipQueries(queryClient)
    }
  }

  function toggle (id: number) {
    if (expanded.value.has(id)) {
      expanded.value.delete(id)
    } else {
      expanded.value.add(id)
    }
  }

  // ---- Effective members -----------------------------------------------------
  const effectiveSummary = computed(() => {
    const users = effectiveMembers.value.filter(m => m.kind === 'user').length
    const groups = effectiveMembers.value.length - users
    return `${users} user${users === 1 ? '' : 's'}, ${groups} group${groups === 1 ? '' : 's'}`
  })

  function effectiveSubtitle (direct: boolean, via: string | null): string {
    const parts: string[] = []
    if (direct) {
      parts.push('Direct')
    }
    if (via) {
      parts.push(`via ${via}`)
    }
    return parts.join(' · ')
  }

  function kindIcon (kind: 'user' | 'group'): string {
    return kind === 'group' ? 'mdi-account-group' : 'mdi-account'
  }
</script>

<template>
  <div v-if="!group && groupQuery.isSuccess.value" class="pa-6 text-medium-emphasis">
    Group not found.
  </div>

  <div v-else-if="group" class="pa-4">
    <!-- Header -->
    <div class="d-flex align-center ga-2 mb-2">
      <v-text-field
        v-if="editingName"
        ref="nameField"
        v-model="nameDraft"
        density="compact"
        hide-details
        :style="{ maxWidth: '400px' }"
        variant="outlined"
        @blur="saveRename"
        @keydown.enter="saveRename"
        @keydown.esc="cancelRename"
      />

      <template v-else>
        <h2 class="text-h5">{{ group.name }}</h2>

        <v-btn
          v-if="canWrite"
          icon="mdi-pencil"
          size="small"
          title="Rename"
          variant="text"
          @click="startRename"
        />
      </template>

      <v-spacer />

      <v-btn
        v-if="canWrite"
        color="red-lighten-1"
        prepend-icon="mdi-delete"
        variant="tonal"
        @click="confirmDelete = true"
      >
        Delete
      </v-btn>
    </div>

    <!-- Member of -->
    <div class="d-flex align-center flex-wrap ga-2 mb-4">
      <span class="text-body-2 text-medium-emphasis mr-1">Member of:</span>

      <v-chip
        v-for="p in parents"
        :key="p.id"
        :closable="canWrite"
        size="small"
        :to="`/groups/${p.id}`"
        @click:close="removeParent(p.id)"
      >
        {{ p.name }}
      </v-chip>

      <span v-if="parentsQuery.isSuccess.value && parents.length === 0" class="text-body-2 text-disabled">
        no groups
      </span>

      <v-menu v-if="canWrite" v-model="parentMenu" :close-on-content-click="false">
        <template #activator="{ props: activator }">
          <v-btn
            v-bind="activator"
            icon="mdi-plus"
            size="x-small"
            title="Add to a group"
            variant="tonal"
          />
        </template>

        <v-card min-width="300">
          <v-autocomplete
            autofocus
            density="compact"
            hide-details
            item-title="name"
            item-value="id"
            :items="parentCandidates"
            label="Add to group"
            :model-value="null"
            variant="solo"
            @update:model-value="addParent"
          />
        </v-card>
      </v-menu>
    </div>

    <v-divider class="mb-4" />

    <!-- Members -->
    <div class="d-flex align-center mb-2">
      <h3 class="text-h6">Members</h3>
      <v-spacer />

      <v-btn-toggle
        v-model="mode"
        color="indigo-lighten-1"
        density="compact"
        mandatory
        variant="outlined"
      >
        <v-btn value="direct">Direct</v-btn>
        <v-btn value="effective">Effective</v-btn>
      </v-btn-toggle>
    </div>

    <template v-if="mode === 'direct'">
      <div v-if="canWrite" class="d-flex align-center ga-2 mb-2">
        <v-autocomplete
          v-model="toAdd"
          chips
          closable-chips
          density="compact"
          hide-details
          item-title="name"
          item-value="id"
          :items="memberCandidates"
          label="Add users or groups"
          multiple
        >
          <template #item="{ props: itemProps, item }">
            <v-list-item v-bind="itemProps" :prepend-icon="kindIcon(item.kind)" />
          </template>
        </v-autocomplete>

        <v-btn
          color="indigo-lighten-1"
          :disabled="toAdd.length === 0"
          :loading="adding"
          @click="addMembers"
        >
          Add
        </v-btn>
      </div>

      <v-list density="compact">
        <template v-for="member in members" :key="member.id">
          <v-list-item>
            <template #prepend>
              <v-btn
                v-if="member.kind === 'group'"
                :icon="expanded.has(member.id) ? 'mdi-chevron-down' : 'mdi-chevron-right'"
                size="x-small"
                variant="text"
                @click="toggle(member.id)"
              />

              <div v-else :style="{ width: '28px' }" />
              <v-icon class="mx-2" :icon="kindIcon(member.kind)" size="small" />
            </template>

            <v-list-item-title>
              <router-link v-if="member.kind === 'group'" class="group-link" :to="`/groups/${member.id}`">
                {{ member.name }}
              </router-link>

              <template v-else>{{ member.name }}</template>
            </v-list-item-title>

            <template #append>
              <v-btn
                v-if="canWrite"
                icon="mdi-close"
                size="small"
                title="Remove from group"
                variant="text"
                @click="removeMember(member.id)"
              />
            </template>
          </v-list-item>

          <NestedMembers v-if="member.kind === 'group' && expanded.has(member.id)" :depth="1" :group-id="member.id" />
        </template>

        <v-list-item v-if="membersQuery.isSuccess.value && members.length === 0" subtitle="No members yet" />
      </v-list>
    </template>

    <template v-else>
      <div class="text-body-2 text-medium-emphasis mb-2">{{ effectiveSummary }}</div>

      <v-list density="compact">
        <v-list-item
          v-for="member in effectiveMembers"
          :key="member.id"
          :prepend-icon="kindIcon(member.kind)"
          :subtitle="effectiveSubtitle(member.direct, member.via)"
          :title="member.name"
          :to="member.kind === 'group' ? `/groups/${member.id}` : undefined"
        />

        <v-list-item v-if="effectiveMembersQuery.isSuccess.value && effectiveMembers.length === 0" subtitle="No members" />
      </v-list>
    </template>

    <v-dialog v-model="confirmDelete" width="auto">
      <v-card :title="`Delete ${group.name}?`">
        <v-card-text>
          Its memberships are removed too. Members of this group are not deleted.
        </v-card-text>

        <template #actions>
          <v-btn color="red-lighten-1" @click="deleteGroup">Delete</v-btn>
          <v-btn @click="confirmDelete = false">Cancel</v-btn>
        </template>
      </v-card>
    </v-dialog>
  </div>
</template>

<style scoped>
  .group-link {
    color: inherit;
    text-decoration: none;
  }

  .group-link:hover {
    text-decoration: underline;
  }
</style>
