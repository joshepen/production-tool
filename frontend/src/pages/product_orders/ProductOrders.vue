<script setup lang="ts">
import type { ProductOrder } from '@/types/DatabaseTypes'
import { useQueryClient } from '@tanstack/vue-query'
import { storeToRefs } from 'pinia'
import { useRouter } from 'vue-router'
import ThingTable from '@/components/ThingTable.vue'
import CreateProductOrderDialog from '@/pages/product_orders/CreateProductOrderDialog.vue'
import EditProductOrderDialog from '@/pages/product_orders/EditProductOrderDialog.vue'
import { OPERATIONS_READ, OPERATIONS_WRITE, useHasPermission, useProductOrderQuery, useStatusQuery } from '@/queries/DatabaseQueries'
import { useBackendApiStore } from '@/stores/backendApi'
import { useCurrentUserStore } from '@/stores/currentUser'
import { computed, ref } from 'vue'

const { userId } = storeToRefs(useCurrentUserStore())
const canRead = useHasPermission(OPERATIONS_READ)
const canWrite = useHasPermission(OPERATIONS_WRITE)
const productOrderQuery = useProductOrderQuery()
const statusQuery = useStatusQuery()
const queryClient = useQueryClient()
const backendApiStore = useBackendApiStore()
const router = useRouter()
const editingId = ref<number>(0)

const headers = computed(() => [
  { title: 'Created At', key: 'created_at', isDatetime: true },
  { title: 'Order ID', key: 'id' },
  { title: 'Product', key: 'product_name' },
  { title: 'Status', key: 'status_name' },
  { title: 'Address', key: 'address' },
  { title: 'Work Orders', key: 'work_orders' },
  ...(canWrite.value ? [{ title: '', key: 'edit', width: '80px' }] : []),
])

async function onDelete(id: number) {
  await backendApiStore._delete('/product_order/' + id)
  // The order's work orders and the stock allocated to them change too
  for (const key of ['product_orders', 'work_orders', 'operations', 'inventory_items']) {
    queryClient.invalidateQueries({ queryKey: [key] })
  }
}

function getName(productOrder: ProductOrder): string {
  return 'Order ' + productOrder.id + ' to ' + productOrder.address
}

function handleStatusChange(po: ProductOrder, status_id: number) {
  backendApiStore.post(`/product_order/${po.id}/status`, { status_id }).then(() => {
    queryClient.invalidateQueries({ queryKey: ['product_orders'] })
  })
}

function navigateToWorkOrders(po: ProductOrder) {
  router.push(`/work_orders/${po.id}`)
}

function onEdit(po: ProductOrder) {
  editingId.value = po.id
}
</script>

<template>
  <div :style="{ display: 'flex', flexDirection: 'column', margin: '10px' }">
    <h1 class="text-center">Product Orders</h1>
    <v-alert
      v-if="!canRead"
      class="mb-4"
      density="compact"
      type="info"
      variant="tonal"
    >
      {{ userId === null ? 'Select a user who has' : 'You need' }} the {{ OPERATIONS_READ }} permission to view product orders.
    </v-alert>

    <template v-else>
      <v-alert
        v-if="!canWrite"
        class="mb-4"
        density="compact"
        type="info"
        variant="tonal"
      >
        Read only: creating, editing and deleting product orders, and changing their status, needs the {{ OPERATIONS_WRITE }} permission.
      </v-alert>

      <ThingTable
        :can-create="canWrite"
        :can-delete="canWrite"
        :custom-columns="['status_name', 'work_orders', 'edit']"
        :get-name
        :headers
        :query="productOrderQuery"
        @delete="onDelete"
      >
        <template #create-dialog="{ open, close }"
          ><CreateProductOrderDialog :model-value="open" @update:model-value="close"
        /></template>
        <template #item.status_name="{ item }">
          <v-select
            v-if="canWrite"
            density="compact"
            item-title="name"
            item-value="id"
            :items="statusQuery.data.value"
            :model-value="item.status_name"
            :style="{ display: 'flex', alignItems: 'center', margin: '0' }"
            variant="plain"
            @update:model-value="(newId) => handleStatusChange(item, newId)"
          />
          <template v-else>{{ item.status_name }}</template>
        </template>
        <template #item.work_orders="{ item }">
          <v-btn variant="text" size="small" @click="navigateToWorkOrders(item)">
            View Work Orders
          </v-btn>
        </template>
        <template #item.edit="{ item }">
          <v-btn size="small" variant="text" @click="onEdit(item)">
            Edit
          </v-btn>
        </template>
      </ThingTable>
      <EditProductOrderDialog
        v-if="editingId && canWrite"
        :open="true"
        :id="editingId"
        @update:open="editingId = 0"
      />
    </template>
  </div>
</template>