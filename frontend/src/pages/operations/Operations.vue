<script setup lang="ts">
  import type { PrettyOperation } from '@/types/DatabaseTypes'
  import { useQueryClient } from '@tanstack/vue-query'
  import { storeToRefs } from 'pinia'
  import { computed, ref } from 'vue'
  import { useRoute, useRouter } from 'vue-router'
  import ThingTable from '@/components/ThingTable.vue'
  import {
    OPERATIONS_READ,
    OPERATIONS_WRITE,
    useAllOperationsQuery,
    useHasPermission,
    useStatusQuery,
    useUserQuery,
    useWorkCenterQuery,
    useWorkOrdersQuery,
  } from '@/queries/DatabaseQueries'
  import { useBackendApiStore } from '@/stores/backendApi'
  import { useCurrentUserStore } from '@/stores/currentUser'

  const route = useRoute()
  const router = useRouter()
  const queryClient = useQueryClient()
  const backendApiStore = useBackendApiStore()
  const { userId } = storeToRefs(useCurrentUserStore())
  const canRead = useHasPermission(OPERATIONS_READ)
  const canWrite = useHasPermission(OPERATIONS_WRITE)
  const operationsQuery = useAllOperationsQuery()
  const workOrdersQuery = useWorkOrdersQuery(ref(0))
  const statusQuery = useStatusQuery()
  const userQuery = useUserQuery()
  const workCenterQuery = useWorkCenterQuery()
  const workCenterId = ref<number | null>(null)
  const assigneeId = ref<number | null>(null)
  // Kept in the URL (?work_order=) so other pages can link to one work order's operations
  const workOrderId = computed<number | null>({
    get: () => Number(route.query.work_order) || null,
    set: id => router.replace({ query: { ...route.query, work_order: id ?? undefined } }),
  })

  const workOrderItems = computed(() =>
    (workOrdersQuery.data.value ?? []).map(({ id, item_name }) => ({ id, label: `#${id} - ${item_name}` })),
  )

  const filteredOperations = computed(() =>
    (operationsQuery.data.value ?? []).filter(operation =>
      (workCenterId.value === null || operation.work_center_id === workCenterId.value)
      && (workOrderId.value === null || operation.work_order_id === workOrderId.value)
      && (assigneeId.value === null || operation.assignee_id === assigneeId.value),
    ),
  )

  const headers = computed(() => [
    { title: 'Work Order', key: 'work_order_id' },
    { title: 'Makes', key: 'item_name' },
    { title: 'Step', key: 'step_order' },
    { title: 'Work Center', key: 'work_center_name' },
    { title: 'Assignee', key: 'assignee_name' },
    { title: 'Status', key: 'status_name' },
    { title: 'Waiting On', key: 'waiting_on' },
    { title: 'Started At', key: 'started_at', isDatetime: true },
    { title: 'Completed At', key: 'completed_at', isDatetime: true },
    ...(canWrite.value ? [{ title: '', key: 'action', width: '120px' }] : []),
  ])

  async function postOperation (operation: PrettyOperation, action: string, body: object = {}) {
    await backendApiStore.post(`/operation/${operation.id}/${action}`, body)
    // A change to an operation can also change its work order, the work orders waiting on it, the product order and the stock
    for (const key of ['operations', 'work_orders', 'product_orders', 'inventory_items']) {
      queryClient.invalidateQueries({ queryKey: [key] })
    }
  }

  function getName (operation: PrettyOperation): string {
    return `Operation #${operation.id}`
  }
</script>

<template>
  <div :style="{ display: 'flex', flexDirection: 'column', margin: '10px' }">
    <h1 class="text-center">WO Operations</h1>

    <v-alert
      v-if="!canRead"
      class="mb-4"
      density="compact"
      type="info"
      variant="tonal"
    >
      {{ userId === null ? 'Select a user who has' : 'You need' }} the {{ OPERATIONS_READ }} permission to view operations.
    </v-alert>

    <ThingTable
      v-else
      :can-create="false"
      :can-delete="false"
      :custom-columns="['work_order_id', 'assignee_name', 'status_name', 'action']"
      :filtered-items="filteredOperations"
      :get-name
      :headers
      :query="operationsQuery"
    >
      <template #filter-end>
        <v-autocomplete
          v-model="workCenterId"
          clearable
          density="compact"
          hide-details="auto"
          item-title="name"
          item-value="id"
          :items="workCenterQuery.data.value ?? []"
          placeholder="Filter by work center"
          :style="{ width: '260px', flex: 'none' }"
          variant="outlined"
        />

        <v-autocomplete
          v-model="workOrderId"
          clearable
          density="compact"
          hide-details="auto"
          item-title="label"
          item-value="id"
          :items="workOrderItems"
          placeholder="Filter by work order"
          :style="{ width: '260px', flex: 'none' }"
          variant="outlined"
        />

        <v-autocomplete
          v-model="assigneeId"
          clearable
          density="compact"
          hide-details="auto"
          item-title="name"
          item-value="id"
          :items="userQuery.data.value ?? []"
          placeholder="Filter by assignee"
          :style="{ width: '260px', flex: 'none' }"
          variant="outlined"
        />
      </template>

      <template #item.work_order_id="{ item }">#{{ item.work_order_id }}</template>

      <template #item.assignee_name="{ item }">
        <v-autocomplete
          v-if="canWrite"
          clearable
          density="compact"
          hide-details
          item-title="name"
          item-value="id"
          :items="userQuery.data.value ?? []"
          :model-value="item.assignee_id ?? null"
          :style="{ minWidth: '180px' }"
          variant="plain"
          @update:model-value="(id) => postOperation(item, 'assignee', { assignee_id: id })"
        />

        <template v-else>{{ item.assignee_name ?? '—' }}</template>
      </template>

      <template #item.status_name="{ item }">
        <v-select
          v-if="canWrite"
          density="compact"
          hide-details
          item-title="name"
          item-value="id"
          :items="statusQuery.data.value ?? []"
          :model-value="item.status_id"
          :style="{ minWidth: '140px' }"
          variant="plain"
          @update:model-value="(id) => postOperation(item, 'status', { status_id: id })"
        />

        <template v-else>{{ item.status_name }}</template>
      </template>

      <template #item.action="{ item }">
        <v-btn
          v-if="item.status_name === 'Not Started'"
          color="primary"
          :disabled="item.waiting_on !== '' || item.unfinished_earlier > 0"
          size="small"
          @click="postOperation(item, 'start')"
        >
          Start
        </v-btn>

        <v-btn
          v-else-if="item.status_name !== 'Completed'"
          color="success"
          :disabled="item.waiting_on !== '' || item.unfinished_earlier > 0"
          size="small"
          @click="postOperation(item, 'complete')"
        >
          Complete
        </v-btn>
      </template>
    </ThingTable>
  </div>
</template>
