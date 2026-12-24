<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useQueryClient } from '@tanstack/vue-query'
import { usePartQuery } from '@/queries/DatabaseQueries'
import { useBackendApiStore } from '@/stores/backendApi'
import { useStatusMessageStore } from '@/stores/statusMessage'

const props = defineProps<{ open: boolean; id: number }>()
const emit = defineEmits(['update:open'])

const backendApiStore = useBackendApiStore()
const partQuery = usePartQuery()
const messageStore = useStatusMessageStore()
const queryClient = useQueryClient()

const address = ref<string>('')
const partId = ref<number>(0)
const orderedPartId = ref<number>(0)

// The ordered part stays in the list even if it is no longer a final product.
const products = computed(() =>
  partQuery.data.value?.filter((part) => part.is_final_product || part.id === orderedPartId.value),
)

async function loadProductOrder() {
  if (!props.id) return
  const res = await backendApiStore.get(`/product_order/${props.id}`)
  address.value = res.data.address
  partId.value = res.data.part_id
  orderedPartId.value = res.data.part_id
}

onMounted(() => {
  loadProductOrder()
})

function close() {
  emit('update:open', false)
}

function saveProductOrder() {
  backendApiStore.put(`/product_order/${props.id}`, { address: address.value, part_id: partId.value }).then(() => {
    messageStore.displayMessage('Successfully updated product order', 'success')
    // The order's work orders and the stock allocated to them change too
    for (const key of ['product_orders', 'work_orders', 'operations', 'inventory_items']) {
      queryClient.invalidateQueries({ queryKey: [key] })
    }
    close()
  })
}

watch(() => props.id, () => {
  if (props.open) {
    loadProductOrder()
  }
})
</script>

<template>
  <v-dialog :model-value="open" width="auto" @update:model-value="$emit('update:open', $event)">
    <v-card>
      <v-card-item><v-card-title>Edit Product Order</v-card-title></v-card-item>
      <div
        :style="{
          display: 'flex',
          flexDirection: 'column',
          gap: '20px',
          alignItems: 'start',
          marginInline: '15px',
          paddingInline: '4px',
        }"
      >
        <v-text-field
          v-model="address"
          density="compact"
          hide-details="auto"
          label="Delivery Address"
          :style="{ minWidth: '280px' }"
        />
        <v-autocomplete
          v-model="partId"
          hide-details="auto"
          item-title="name"
          item-value="id"
          :items="products"
          label="Product"
          :style="{ minWidth: '320px' }"
        />
      </div>
      <template #actions>
        <v-btn color="indigo-lighten-1" @click="saveProductOrder">Confirm</v-btn>
        <v-btn color="red-lighten-1" @click="close">Cancel</v-btn>
      </template>
    </v-card>
  </v-dialog>
</template>