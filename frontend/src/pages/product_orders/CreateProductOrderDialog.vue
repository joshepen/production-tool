<script setup lang="ts">
import { useQueryClient } from '@tanstack/vue-query'
import { ref, watch } from 'vue'
import { useFinalProductQuery } from '@/queries/DatabaseQueries'
import { useBackendApiStore } from '@/stores/backendApi'
import { useStatusMessageStore } from '@/stores/statusMessage'

const model = defineModel<boolean>()
const backendApiStore = useBackendApiStore()
const productQuery = useFinalProductQuery()
const messageStore = useStatusMessageStore()
const queryClient = useQueryClient()

const address = ref<string>('')
const partId = ref<number>(0)

function createProductOrder() {
  const data = { address: address.value, part_id: partId.value }
  backendApiStore.post('/product_order', data).then(() => {
    model.value = false
    messageStore.displayMessage('Successfully created product order', 'success')
    // The order's work orders and the stock allocated to them change too
    for (const key of ['product_orders', 'work_orders', 'operations', 'inventory_items']) {
      queryClient.invalidateQueries({ queryKey: [key] })
    }
  })
}

function clearFields() {
  address.value = ''
  partId.value = 0
}

watch(model, (val) => {
  if (val) {
    clearFields()
  }
})
</script>

<template>
  <v-dialog v-model="model" width="auto">
    <v-card>
      <v-card-item><v-card-title>Create Product Order</v-card-title></v-card-item>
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
          :items="productQuery.data.value"
          label="Product"
          :style="{ minWidth: '320px' }"
        />
      </div>
      <template #actions>
        <v-btn color="indigo-lighten-1" @click="createProductOrder">Confirm</v-btn>
        <v-btn color="red-lighten-1" @click="model = false">Cancel</v-btn>
      </template>
    </v-card>
  </v-dialog>
</template>