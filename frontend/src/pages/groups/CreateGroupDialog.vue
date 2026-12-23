<script setup lang="ts">
  import { useQueryClient } from '@tanstack/vue-query'
  import { ref, watch } from 'vue'
  import { useGroupQuery } from '@/queries/DatabaseQueries'
  import { useBackendApiStore } from '@/stores/backendApi'
  import { useStatusMessageStore } from '@/stores/statusMessage'
  import { invalidateMembershipQueries, setDirectGroups } from '@/utils/groupMembership'
  const model = defineModel<boolean>()
  const emit = defineEmits<{ created: [id: number] }>()
  const backendApiStore = useBackendApiStore()
  const messageStore = useStatusMessageStore()
  const queryClient = useQueryClient()
  const groupQuery = useGroupQuery()

  const name = ref<string>('')
  const parentGroupIds = ref<number[]>([])

  async function createGroup () {
    const res = await backendApiStore.post('/group', { name: name.value })
    const id = Number(res.data)
    try {
      await setDirectGroups(id, [], parentGroupIds.value)
      messageStore.displayMessage('Successfully created group', 'success')
      model.value = false
      emit('created', id)
    } finally {
      invalidateMembershipQueries(queryClient)
    }
  }

  function clearFields () {
    name.value = ''
    parentGroupIds.value = []
  }

  watch(model, val => {
    if (val) {
      clearFields()
    }
  })
</script>

<template>
  <v-dialog v-model="model" width="auto">
    <v-card>
      <v-card-item><v-card-title>Create Group</v-card-title></v-card-item>

      <div
        :style="{
          display: 'flex',
          flexDirection: 'column',
          gap: '20px',
          alignItems: 'start',
          marginInline: '15px',
        }"
      >
        <v-text-field
          v-model="name"
          density="compact"
          hide-details="auto"
          label="Group Name"
          :style="{ minWidth: '300px' }"
        />

        <v-autocomplete
          v-model="parentGroupIds"
          chips
          closable-chips
          hide-details="auto"
          item-title="name"
          item-value="id"
          :items="groupQuery.data.value"
          label="Member Of"
          multiple
          :style="{ minWidth: '300px' }"
        />
      </div>

      <template #actions>
        <v-btn color="indigo-lighten-1" @click="createGroup">Confirm</v-btn>
        <v-btn color="red-lighten-1" @click="model = false">Cancel</v-btn>
      </template>
    </v-card>
  </v-dialog>
</template>
