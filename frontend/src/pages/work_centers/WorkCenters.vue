<script setup lang="ts">
import { computed, ref } from 'vue'
import { storeToRefs } from 'pinia'
import type { WorkCenter } from '@/types/DatabaseTypes'
import { useQueryClient } from '@tanstack/vue-query'
import ThingTable from '@/components/ThingTable.vue'
import CreateWorkCenterDialog from '@/pages/work_centers/CreateWorkCenterDialog.vue'
import EditWorkCenterDialog from '@/pages/work_centers/EditWorkCenterDialog.vue'
import { OPERATIONS_READ, OPERATIONS_WRITE, useHasPermission, usePrettyWorkCenterQuery } from '@/queries/DatabaseQueries'
import { useBackendApiStore } from '@/stores/backendApi'
import { useCurrentUserStore } from '@/stores/currentUser'
const { userId } = storeToRefs(useCurrentUserStore())
const canRead = useHasPermission(OPERATIONS_READ)
const canWrite = useHasPermission(OPERATIONS_WRITE)
const workCenterQuery = usePrettyWorkCenterQuery()
const queryClient = useQueryClient()
const backendApiStore = useBackendApiStore()
const editingId = ref<number>(0)
const headers = computed(() => [
  { title: 'Name', key: 'name' },
  { title: 'Description', key: 'description' },
  ...(canWrite.value ? [{ title: '', key: 'edit', width: '80px' }] : []),
])

async function onDelete(id: number) {
  await backendApiStore._delete('/work_center/' + id)
  queryClient.invalidateQueries({ queryKey: ['work_centers'] })
  queryClient.invalidateQueries({ queryKey: ['pretty_work_centers'] })
}

function getName(workCenter: WorkCenter): string {
  return workCenter.name
}

function onEdit(workCenter: WorkCenter) {
  editingId.value = workCenter.id
}
</script>

<template>
  <div :style="{ display: 'flex', flexDirection: 'column', margin: '10px' }">
    <h1 class="text-center">Work Centers</h1>
    <v-alert
      v-if="!canRead"
      class="mb-4"
      density="compact"
      type="info"
      variant="tonal"
    >
      {{ userId === null ? 'Select a user who has' : 'You need' }} the {{ OPERATIONS_READ }} permission to view work centers.
    </v-alert>

    <template v-else>
      <v-alert
        v-if="!canWrite"
        class="mb-4"
        density="compact"
        type="info"
        variant="tonal"
      >
        Read only: creating, editing and deleting work centers needs the {{ OPERATIONS_WRITE }} permission.
      </v-alert>

      <ThingTable :can-create="canWrite" :can-delete="canWrite" :custom-columns="['edit']" :get-name :headers :query="workCenterQuery" @delete="onDelete">
        <template #create-dialog="{ open, close }"
          ><CreateWorkCenterDialog :model-value="open" @update:model-value="close"
        /></template>
        <template #item.edit="{ item }">
          <v-btn size="small" variant="text" @click="onEdit(item)">
            Edit
          </v-btn>
        </template>
      </ThingTable>
      <EditWorkCenterDialog
        v-if="editingId && canWrite"
        :open="true"
        :id="editingId"
        @update:open="editingId = 0"
      />
    </template>
  </div>
</template>