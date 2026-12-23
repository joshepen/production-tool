<script setup lang="ts">
  import type { MyOperation } from '@/types/DatabaseTypes'
  import { useQueryClient } from '@tanstack/vue-query'
  import { storeToRefs } from 'pinia'
  import { computed, ref } from 'vue'
  import ThingTable from '@/components/ThingTable.vue'
  import { OPERATIONS_READ, useHasPermission, useMyOperationsQuery } from '@/queries/DatabaseQueries'
  import { useBackendApiStore } from '@/stores/backendApi'
  import { useCurrentUserStore } from '@/stores/currentUser'

  const queryClient = useQueryClient()
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  const operationsQuery = useMyOperationsQuery()
  // The WO Operations page needs this, working on your own operations does not
  const canViewAllOperations = useHasPermission(OPERATIONS_READ)

  const showCompleted = ref(false)
  const operations = computed(() =>
    (operationsQuery.data.value ?? [])
      .filter(operation => showCompleted.value || operation.status_name !== 'Completed')
      .map(operation => ({ ...operation, blocked_by: getBlockedBy(operation) })),
  )

  const headers = [
    { title: 'Work Order', key: 'work_order_id' },
    { title: 'Makes', key: 'item_name' },
    { title: 'Step', key: 'step_order' },
    { title: 'Work Center', key: 'work_center_name' },
    { title: 'Status', key: 'status_name' },
    { title: 'Waiting On', key: 'blocked_by' },
    { title: 'Started At', key: 'started_at', isDatetime: true },
    { title: 'Completed At', key: 'completed_at', isDatetime: true },
    { title: '', key: 'action', width: '120px' },
  ]

  /** What has to be finished before the operation can be started or completed, empty when nothing. */
  function getBlockedBy (operation: MyOperation): string {
    if (operation.status_name === 'Completed') return ''
    if (operation.waiting_on) return `Parts: ${operation.waiting_on}`
    return operation.unfinished_earlier > 0 ? 'Earlier operations' : ''
  }

  async function postOperation (operation: MyOperation, action: 'start' | 'complete') {
    await backendApiStore.post(`/operation/${operation.id}/${action}`, {})
    for (const key of ['operations', 'work_orders', 'product_orders', 'inventory_items']) {
      queryClient.invalidateQueries({ queryKey: [key] })
    }
  }

  function getName (operation: MyOperation): string {
    return `Operation ${operation.step_order} - ${operation.work_center_name}`
  }
</script>

<template>
  <div :style="{ display: 'flex', flexDirection: 'column', margin: '10px' }">
    <h1 class="text-center">My Operations</h1>

    <v-alert
      v-if="userId === null"
      class="mb-4"
      density="compact"
      type="info"
      variant="tonal"
    >
      Select a user to see the operations assigned to them.
    </v-alert>

    <ThingTable
      v-else
      :can-create="false"
      :can-delete="false"
      :custom-columns="['work_order_id', 'action']"
      :filtered-items="operations"
      :get-name
      :headers
      :query="operationsQuery"
    >
      <template #filter-end>
        <!-- The compact switch's thumb is drawn 6px outside its box; the margin makes up for it -->
        <v-switch
          v-model="showCompleted"
          color="indigo-lighten-1"
          density="compact"
          hide-details
          label="Show completed"
          :style="{ flex: 'none', marginInlineStart: '6px' }"
        />
      </template>

      <template #item.work_order_id="{ item }">
        <router-link v-if="canViewAllOperations" :to="`/operations?work_order=${item.work_order_id}`">
          #{{ item.work_order_id }}
        </router-link>

        <template v-else>#{{ item.work_order_id }}</template>
      </template>

      <template #item.action="{ item }">
        <v-btn
          v-if="item.status_name === 'Not Started'"
          color="primary"
          :disabled="item.blocked_by !== ''"
          size="small"
          @click="postOperation(item, 'start')"
        >
          Start
        </v-btn>

        <v-btn
          v-else-if="item.status_name !== 'Completed'"
          color="success"
          :disabled="item.blocked_by !== ''"
          size="small"
          @click="postOperation(item, 'complete')"
        >
          Complete
        </v-btn>
      </template>
    </ThingTable>
  </div>
</template>
