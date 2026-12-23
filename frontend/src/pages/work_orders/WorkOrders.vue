<script setup lang="ts">
import type { PrettyWorkOrder } from '@/types/DatabaseTypes'
import { useQueryClient } from '@tanstack/vue-query'
import { ref, watch, computed } from 'vue'
import ThingTable from '@/components/ThingTable.vue'
import { useWorkOrderQuery, useStatusQuery, useUserQuery } from '@/queries/DatabaseQueries'
import { useBackendApiStore } from '@/stores/backendApi'
import { useRoute, useRouter } from 'vue-router'

const route = useRoute()
const router = useRouter()
const productOrderId = computed(() => parseInt(route.params.productOrderId as string) || 0)
const workOrderQuery = useWorkOrderQuery(productOrderId.value)
const statusQuery = useStatusQuery()
const userQuery = useUserQuery()
const queryClient = useQueryClient()
const backendApiStore = useBackendApiStore()

const headers = [
  { title: 'Step Order', key: 'step_order' },
  { title: 'Work Center', key: 'work_center_name' },
  { title: 'Assignee', key: 'assignee_name' },
  { title: 'Status', key: 'status_name' },
  { title: 'Started At', key: 'started_at', isDatetime: true },
  { title: 'Completed At', key: 'completed_at', isDatetime: true },
]

async function handleStatusChange(wo: PrettyWorkOrder, status_id: number) {
  await backendApiStore.post(`/work_order/${wo.id}/status`, { status_id })
  queryClient.invalidateQueries({ queryKey: ['work_orders', productOrderId.value] })
}

async function handleAssigneeChange(wo: PrettyWorkOrder, userId: number | null) {
  await backendApiStore.post(`/work_order/${wo.id}/assignee`, { assignee_id: userId })
  queryClient.invalidateQueries({ queryKey: ['work_orders', productOrderId.value] })
}

async function handleStart(wo: PrettyWorkOrder) {
  await backendApiStore.post(`/work_order/${wo.id}/start`, {})
  queryClient.invalidateQueries({ queryKey: ['work_orders', productOrderId.value] })
}

async function handleComplete(wo: PrettyWorkOrder) {
  await backendApiStore.post(`/work_order/${wo.id}/complete`, {})
  queryClient.invalidateQueries({ queryKey: ['work_orders', productOrderId.value] })
}

function getName(wo: PrettyWorkOrder): string {
  return `Work Order ${wo.id} - ${wo.work_center_name}`
}
</script>

<template>
  <div :style="{ display: 'flex', flexDirection: 'column', margin: '10px' }">
    <div :style="{ display: 'grid', gridTemplateColumns: '1fr auto 1fr', alignItems: 'center', gap: '10px' }">
      <v-btn rounded="lg" size="small" :style="{ justifySelf: 'start' }" @click="router.back()"
      >Back</v-btn
    >
      <h1 class="text-center">Work Orders for Product Order #{{ productOrderId }}</h1>
    </div>
    <ThingTable
      :can-create="false"
      :can-delete="false"
      :custom-columns="['assignee_name', 'status_name']"
      :get-name
      :headers
      :query="workOrderQuery"
    >
      <template #item.assignee_name="{ item }">
        <v-autocomplete
          density="compact"
          item-title="name"
          item-value="id"
          :items="userQuery.data.value ?? []"
          :model-value="item.assignee_id ?? null"
          :style="{ minWidth: '180px' }"
          variant="plain"
          clearable
          @update:model-value="(newId) => handleAssigneeChange(item, newId)"
        />
      </template>
      <template #item.status_name="{ item }">
        <v-select
          density="compact"
          item-title="name"
          item-value="id"
          :items="statusQuery.data.value"
          :model-value="item.status_name"
          :style="{ display: 'flex', alignItems: 'center', margin: '0' }"
          variant="plain"
          @update:model-value="(newId) => handleStatusChange(item, newId)"
        />
      </template>
      <template #item.started_at="{ item }">
        <div :style="{ display: 'flex', alignItems: 'center', gap: '5px' }">
          <span>{{ item.started_at && !isNaN(new Date(item.started_at).getTime()) ? new Date(item.started_at).toLocaleString() : 'Not started' }}</span>
          <v-btn
            v-if="item.status_name === 'Not Started'"
            size="x-small"
            color="primary"
            @click="handleStart(item)"
          >
            Start
          </v-btn>
        </div>
      </template>
      <template #item.completed_at="{ item }">
        <div :style="{ display: 'flex', alignItems: 'center', gap: '5px' }">
          <span>{{ item.completed_at && !isNaN(new Date(item.completed_at).getTime()) ? new Date(item.completed_at).toLocaleString() : 'Incomplete' }}</span>
          <v-btn
            v-if="item.status_name === 'In Progress'"
            size="x-small"
            color="success"
            @click="handleComplete(item)"
          >
            Complete
          </v-btn>
        </div>
      </template>
    </ThingTable>
  </div>
</template>