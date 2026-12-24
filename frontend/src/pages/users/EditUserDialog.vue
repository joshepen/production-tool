<script setup lang="ts">
  import { useQueryClient } from '@tanstack/vue-query'
  import { onMounted, ref, watch } from 'vue'
  import { useGroupQuery } from '@/queries/DatabaseQueries'
  import { useBackendApiStore } from '@/stores/backendApi'
  import { useStatusMessageStore } from '@/stores/statusMessage'
  import { getDirectGroupIds, invalidateMembershipQueries, setDirectGroups } from '@/utils/groupMembership'

  const props = defineProps<{ open: boolean, id: number }>()
  const emit = defineEmits(['update:open'])

  const backendApiStore = useBackendApiStore()
  const groupQuery = useGroupQuery()
  const messageStore = useStatusMessageStore()
  const queryClient = useQueryClient()

  const firstName = ref<string>('')
  const lastName = ref<string>('')
  const groupIds = ref<number[]>([])
  let loadedGroupIds: number[] = []
  const hiredAt = ref<Date>(new Date())

  async function loadUser () {
    if (!props.id) return
    const [res, groups] = await Promise.all([backendApiStore.get(`/user/${props.id}`), getDirectGroupIds(props.id)])
    firstName.value = res.data.first_name
    lastName.value = res.data.last_name
    groupIds.value = groups
    loadedGroupIds = groups
    hiredAt.value = new Date(res.data.hired_at)
  }

  onMounted(() => {
    loadUser()
  })

  function close () {
    emit('update:open', false)
  }

  async function saveUser () {
    const data = {
      first_name: firstName.value,
      last_name: lastName.value,
      hired_at: hiredAt.value,
    }
    try {
      await backendApiStore.put(`/user/${props.id}`, data)
      await setDirectGroups(props.id, loadedGroupIds, groupIds.value)
      messageStore.displayMessage('Successfully updated user', 'success')
      close()
    } finally {
      invalidateMembershipQueries(queryClient)
    }
  }

  watch(() => props.id, () => {
    if (props.open) {
      loadUser()
    }
  })
</script>

<template>
  <v-dialog :model-value="open" width="auto" @update:model-value="$emit('update:open', $event)">
    <v-card>
      <v-card-item><v-card-title>Edit User</v-card-title></v-card-item>

      <div
        :style="{
          display: 'flex',
          flexDirection: 'column',
          gap: '20px',
          alignItems: 'start',
          marginInline: '15px',
        }"
      >
        <div :style="{ display: 'flex', alignItems: 'center', gap: '10px' }">
          <v-text-field
            v-model="firstName"
            density="compact"
            hide-details="auto"
            label="First Name"
            :style="{ minWidth: '250px' }"
          />

          <v-text-field
            v-model="lastName"
            density="compact"
            hide-details="auto"
            label="Last Name"
            :style="{ minWidth: '250px' }"
          />
        </div>

        <v-autocomplete
          v-model="groupIds"
          chips
          closable-chips
          hide-details="auto"
          item-title="name"
          item-value="id"
          :items="groupQuery.data.value"
          label="Groups"
          multiple
          :style="{ minWidth: '300px' }"
        />

        <v-date-picker
          v-model="hiredAt"
          landscape
          :style="{
            transform: 'scale(0.65)',
            transformOrigin: 'top center',
            marginBottom: '-110px',
          }"
          title="Hired At"
        />
      </div>

      <template #actions>
        <v-btn color="indigo-lighten-1" @click="saveUser">Confirm</v-btn>
        <v-btn color="red-lighten-1" @click="close">Cancel</v-btn>
      </template>
    </v-card>
  </v-dialog>
</template>
