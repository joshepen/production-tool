<script setup lang="ts">
  import type { PrettyWorkOrder } from '@/types/DatabaseTypes'
  import type { UseQueryReturnType } from '@tanstack/vue-query'
  import ThingTable from '@/components/ThingTable.vue'

  defineProps<{
    query: UseQueryReturnType<PrettyWorkOrder[], Error>
  }>()

  const headers = [
    { title: 'Work Order', key: 'id' },
    { title: 'Makes', key: 'item_name' },
    { title: 'Product Order', key: 'product_name' },
    { title: 'Status', key: 'status_name' },
    { title: 'Waiting On', key: 'waiting_on' },
    { title: 'Operations Completed', key: 'completed_operations' },
    { title: 'Started At', key: 'started_at', isDatetime: true },
    { title: 'Completed At', key: 'completed_at', isDatetime: true },
    { title: '', key: 'operations', width: '160px' },
  ]

  function getName (wo: PrettyWorkOrder): string {
    return `Work Order #${wo.id}`
  }
</script>

<template>
  <ThingTable
    :can-create="false"
    :can-delete="false"
    :custom-columns="['id', 'item_name', 'product_name', 'completed_operations', 'operations']"
    :get-name
    :headers
    :query
  >
    <template #filter>
      <slot name="filter" />
    </template>

    <template #item.id="{ item }">#{{ item.id }}</template>
    <template #item.item_name="{ item }">{{ item.quantity }} × {{ item.item_name }}</template>
    <template #item.product_name="{ item }">#{{ item.product_order_id }} - {{ item.product_name }}</template>

    <template #item.completed_operations="{ item }">
      {{ item.completed_operations }} / {{ item.operation_count }}
    </template>

    <template #item.operations="{ item }">
      <v-btn size="small" :to="`/operations?work_order=${item.id}`" variant="text">View Operations</v-btn>
    </template>
  </ThingTable>
</template>
