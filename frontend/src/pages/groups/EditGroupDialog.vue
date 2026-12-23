<script setup lang="ts">
  import { useQueryClient } from '@tanstack/vue-query'
  import { computed, onMounted, ref } from 'vue'
  import { useGroupMembersQuery, useGroupQuery, useUserQuery } from '@/queries/DatabaseQueries'
  import { useBackendApiStore } from '@/stores/backendApi'
  import { useStatusMessageStore } from '@/stores/statusMessage'
  import { getDirectGroupIds, setDirectGroups } from '@/utils/groupMembership'

  const props = defineProps<{ open: boolean, id: number }>()
  const emit = defineEmits(['update:open'])

  const backendApiStore = useBackendApiStore()
  const messageStore = useStatusMessageStore()
  const queryClient = useQueryClient()
  const groupQuery = useGroupQuery()
  const userQuery = useUserQuery()
  const membersQuery = useGroupMembersQuery(props.id)

  const name = ref<string>('')
  const parentGroupIds = ref<number[]>([])
  let loadedParentGroupIds: number[] = []
  const newMemberId = ref<number | null>(null)

  // Groups this group could be placed in (not itself; the backend rejects cycles).
  const parentGroupOptions = computed(() => (groupQuery.data.value ?? []).filter(g => g.id !== props.id))

  // Users and groups that could be added as members. Users and groups share one id space.
  const memberOptions = computed(() => {
    const existing = new Set((membersQuery.data.value ?? []).map(m => m.id))
    const users = (userQuery.data.value ?? []).map(u => ({
      id: u.id,
      title: `${u.first_name} ${u.last_name}`,
      subtitle: 'User',
    }))
    const groups = (groupQuery.data.value ?? []).map(g => ({ id: g.id, title: g.name, subtitle: 'Group' }))
    return [...users, ...groups].filter(o => o.id !== props.id && !existing.has(o.id))
  })

  async function loadGroup () {
    const [res, parents] = await Promise.all([
      backendApiStore.get(`/group/${props.id}`),
      getDirectGroupIds(props.id),
    ])
    name.value = res.data.name
    parentGroupIds.value = parents
    loadedParentGroupIds = parents
  }

  onMounted(() => {
    loadGroup()
  })

  function close () {
    emit('update:open', false)
  }

  function invalidateMemberships () {
    queryClient.invalidateQueries({ queryKey: ['group_members'] })
    queryClient.invalidateQueries({ queryKey: ['users'] })
  }

  async function addMember () {
    if (newMemberId.value === null) return
    try {
      await backendApiStore.post(`/group/${props.id}/member`, { member_id: newMemberId.value })
      newMemberId.value = null
    } finally {
      invalidateMemberships()
    }
  }

  async function removeMember (memberId: number) {
    try {
      await backendApiStore._delete(`/group/${props.id}/member/${memberId}`)
    } finally {
      invalidateMemberships()
    }
  }

  async function saveGroup () {
    try {
      await backendApiStore.put(`/group/${props.id}`, { name: name.value })
      await setDirectGroups(props.id, loadedParentGroupIds, parentGroupIds.value)
      messageStore.displayMessage('Successfully updated group', 'success')
      close()
    } finally {
      queryClient.invalidateQueries({ queryKey: ['groups'] })
      invalidateMemberships()
    }
  }
</script>

<template>
  <v-dialog :model-value="open" width="auto" @update:model-value="$emit('update:open', $event)">
    <v-card>
      <v-card-item><v-card-title>Edit Group</v-card-title></v-card-item>

      <div
        :style="{
          display: 'flex',
          flexDirection: 'column',
          gap: '20px',
          alignItems: 'stretch',
          marginInline: '15px',
          minWidth: '400px',
        }"
      >
        <v-text-field
          v-model="name"
          density="compact"
          hide-details="auto"
          label="Group Name"
        />

        <v-autocomplete
          v-model="parentGroupIds"
          chips
          closable-chips
          hide-details="auto"
          item-title="name"
          item-value="id"
          :items="parentGroupOptions"
          label="Member Of"
          multiple
        />

        <div>
          <div class="text-subtitle-1">Members</div>

          <v-list density="compact">
            <v-list-item
              v-for="member in membersQuery.data.value"
              :key="member.id"
              :prepend-icon="member.kind === 'group' ? 'mdi-account-group' : 'mdi-account'"
              :title="member.name"
            >
              <template #append>
                <v-btn
                  icon="mdi-close"
                  size="small"
                  variant="text"
                  @click="removeMember(member.id)"
                />
              </template>
            </v-list-item>

            <v-list-item v-if="!membersQuery.data.value?.length" subtitle="No members" />
          </v-list>

          <div :style="{ display: 'flex', alignItems: 'center', gap: '10px' }">
            <v-autocomplete
              v-model="newMemberId"
              density="compact"
              hide-details="auto"
              item-title="title"
              item-value="id"
              :items="memberOptions"
              label="Add user or group"
            >
              <template #item="{ props: itemProps, item }">
                <v-list-item v-bind="itemProps" :subtitle="item.subtitle" />
              </template>
            </v-autocomplete>

            <v-btn :disabled="newMemberId === null" variant="tonal" @click="addMember">Add</v-btn>
          </div>

          <div class="text-caption">Members are added and removed immediately.</div>
        </div>
      </div>

      <template #actions>
        <v-btn color="indigo-lighten-1" @click="saveGroup">Confirm</v-btn>
        <v-btn color="red-lighten-1" @click="close">Cancel</v-btn>
      </template>
    </v-card>
  </v-dialog>
</template>
