<script setup lang="ts">
  import { storeToRefs } from 'pinia'
  import { computed, ref } from 'vue'
  import { useRouter } from 'vue-router'
  import WorkOrderTable from '@/pages/work_orders/WorkOrderTable.vue'
  import { OPERATIONS_READ, useHasPermission, useProductOrderQuery, useWorkOrdersQuery } from '@/queries/DatabaseQueries'
  import { useCurrentUserStore } from '@/stores/currentUser'

  const router = useRouter()
  const { userId } = storeToRefs(useCurrentUserStore())
  const canRead = useHasPermission(OPERATIONS_READ)
  const productOrderQuery = useProductOrderQuery()
  const workOrdersQuery = useWorkOrdersQuery(ref(0))

  const productOrderItems = computed(() =>
    (productOrderQuery.data.value ?? []).map(po => ({ id: po.id, label: `#${po.id} - ${po.address}` })),
  )

  function onFilter (productOrderId: number | null) {
    if (productOrderId) router.push(`/work_orders/${productOrderId}`)
  }
</script>

<template>
  <div :style="{ display: 'flex', flexDirection: 'column', margin: '10px' }">
    <h1 class="text-center">Work Orders</h1>

    <v-alert
      v-if="!canRead"
      class="mb-4"
      density="compact"
      type="info"
      variant="tonal"
    >
      {{ userId === null ? 'Select a user who has' : 'You need' }} the {{ OPERATIONS_READ }} permission to view work orders.
    </v-alert>

    <template v-else>
      <WorkOrderTable :query="workOrdersQuery">
        <template #filter>
          <v-select
            density="compact"
            hide-details="auto"
            item-title="label"
            item-value="id"
            :items="productOrderItems"
            :model-value="null"
            placeholder="Filter by product order"
            :style="{ width: '260px', flex: 'none' }"
            variant="outlined"
            @update:model-value="onFilter"
          />
        </template>
      </WorkOrderTable>
    </template>
  </div>
</template>
