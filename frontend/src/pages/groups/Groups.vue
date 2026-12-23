<script setup lang="ts">
  import type { Group } from '@/types/DatabaseTypes'
  import { useQueryClient } from '@tanstack/vue-query'
  import { ref } from 'vue'
  import ThingTable from '@/components/ThingTable.vue'
  import CreateGroupDialog from '@/pages/groups/CreateGroupDialog.vue'
  import EditGroupDialog from '@/pages/groups/EditGroupDialog.vue'
  import { useGroupQuery } from '@/queries/DatabaseQueries'
  import { useBackendApiStore } from '@/stores/backendApi'
  const groupQuery = useGroupQuery()
  const queryClient = useQueryClient()
  const backendApiStore = useBackendApiStore()
  const editingId = ref<number>(0)
  const headers = [{ title: 'Group Name', key: 'name' }, { title: '', key: 'edit', width: '80px' }]

  async function onDelete (id: number) {
    await backendApiStore._delete('/group/' + id)
    queryClient.invalidateQueries({ queryKey: ['groups'] })
    queryClient.invalidateQueries({ queryKey: ['group_members'] })
    queryClient.invalidateQueries({ queryKey: ['users'] })
  }

  function getName (group: Group): string {
    return group.name
  }

  function onEdit (group: Group) {
    editingId.value = group.id
  }
</script>

<template>
  <div :style="{ display: 'flex', flexDirection: 'column', margin: '10px' }">
    <h1>Groups</h1>

    <ThingTable
      :custom-columns="['edit']"
      :get-name
      :headers
      :query="groupQuery"
      @delete="onDelete"
    >
      <template #create-dialog="{ open, close }"><CreateGroupDialog
        :model-value="open"
        @update:model-value="close"
      /></template>

      <template #item.edit="{ item }">
        <v-btn size="small" variant="text" @click="onEdit(item)">
          Edit
        </v-btn>
      </template>
    </ThingTable>

    <EditGroupDialog
      v-if="editingId"
      :id="editingId"
      :open="true"
      @update:open="editingId = 0"
    />
  </div>
</template>
