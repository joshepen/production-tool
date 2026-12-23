<script setup lang="ts">
  import { storeToRefs } from 'pinia'
  import { computed } from 'vue'
  import { useRoute, useRouter } from 'vue-router'
  import WorkOrderTable from '@/pages/work_orders/WorkOrderTable.vue'
  import { OPERATIONS_READ, useHasPermission, useWorkOrdersQuery } from '@/queries/DatabaseQueries'
  import { useCurrentUserStore } from '@/stores/currentUser'

  const route = useRoute()
  const router = useRouter()
  const { userId } = storeToRefs(useCurrentUserStore())
  const canRead = useHasPermission(OPERATIONS_READ)
  const productOrderId = computed(() => Number(route.params.productOrderId) || 0)
  const workOrdersQuery = useWorkOrdersQuery(productOrderId)
</script>

<template>
  <div :style="{ display: 'flex', flexDirection: 'column', margin: '10px' }">
    <div :style="{ display: 'grid', gridTemplateColumns: '1fr auto 1fr', alignItems: 'center', gap: '10px' }">
      <v-btn rounded="lg" size="small" :style="{ justifySelf: 'start' }" @click="router.back()">Back</v-btn>
      <h1 class="text-center">Work Orders for Product Order #{{ productOrderId }}</h1>
    </div>

    <v-alert
      v-if="!canRead"
      class="mb-4"
      density="compact"
      type="info"
      variant="tonal"
    >
      {{ userId === null ? 'Select a user who has' : 'You need' }} the {{ OPERATIONS_READ }} permission to view work orders.
    </v-alert>

    <WorkOrderTable v-else :query="workOrdersQuery" />
  </div>
</template>
