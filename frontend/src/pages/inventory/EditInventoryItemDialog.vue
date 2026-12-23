<script setup lang="ts">
  import type { InventoryItem } from '@/types/DatabaseTypes'
  import { useQueryClient } from '@tanstack/vue-query'
  import { computed, onMounted, ref } from 'vue'
  import { useBackendApiStore } from '@/stores/backendApi'
  import { useStatusMessageStore } from '@/stores/statusMessage'

  const props = defineProps<{ open: boolean, id: number }>()
  const emit = defineEmits(['update:open'])

  const backendApiStore = useBackendApiStore()
  const messageStore = useStatusMessageStore()
  const queryClient = useQueryClient()

  const item = ref<InventoryItem>()
  const quantity = ref<number | null>(null)
  const isValid = computed(() => item.value !== undefined && quantity.value !== null)

  // Confirm stays disabled until this has loaded the item
  onMounted(async () => {
    const res = await backendApiStore.get(`/inventory_item/${props.id}`)
    item.value = res.data
    quantity.value = res.data.quantity
  })

  function close () {
    emit('update:open', false)
  }

  async function saveItem () {
    await backendApiStore.put(`/inventory_item/${props.id}`, { quantity: quantity.value })
    messageStore.displayMessage('Successfully updated stock', 'success')
    close()
    // Changing the stock can also change which operations have their parts
    for (const key of ['inventory_items', 'work_orders', 'operations']) {
      queryClient.invalidateQueries({ queryKey: [key] })
    }
  }
</script>

<template>
  <v-dialog :model-value="open" width="auto" @update:model-value="$emit('update:open', $event)">
    <v-card>
      <v-card-item><v-card-title>Edit Stock</v-card-title></v-card-item>

      <div
        :style="{
          display: 'flex',
          flexDirection: 'column',
          gap: '20px',
          marginInline: '15px',
          width: '400px',
          maxWidth: '100%',
        }"
      >
        <span>{{ item?.part_name }}</span>

        <v-number-input
          v-model="quantity"
          density="compact"
          :hint="`${item?.allocated ?? 0} allocated to operations`"
          label="On Hand"
          :max="2147483647"
          :min="0"
          persistent-hint
          :precision="0"
        />
      </div>

      <template #actions>
        <v-btn color="indigo-lighten-1" :disabled="!isValid" @click="saveItem">Confirm</v-btn>
        <v-btn color="red-lighten-1" @click="close">Cancel</v-btn>
      </template>
    </v-card>
  </v-dialog>
</template>
