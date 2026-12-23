<script setup lang="ts">
  import type { InventoryItem } from '@/types/DatabaseTypes'
  import { storeToRefs } from 'pinia'
  import { computed, ref } from 'vue'
  import ThingTable from '@/components/ThingTable.vue'
  import EditInventoryItemDialog from '@/pages/inventory/EditInventoryItemDialog.vue'
  import { INVENTORY_READ, INVENTORY_WRITE, useHasPermission, useInventoryQuery } from '@/queries/DatabaseQueries'
  import { useCurrentUserStore } from '@/stores/currentUser'

  // Lists every part. Viewing needs inventory.read; changing counts needs inventory.write (which implies inventory.read).
  const inventoryQuery = useInventoryQuery()
  const canRead = useHasPermission(INVENTORY_READ)
  const canWrite = useHasPermission(INVENTORY_WRITE)
  const { userId } = storeToRefs(useCurrentUserStore())
  const editingId = ref<number>(0)
  const headers = computed(() => [
    { title: 'Part', key: 'part_name' },
    { title: 'Description', key: 'description' },
    { title: 'On Hand', key: 'quantity' },
    { title: 'Allocated', key: 'allocated' },
    { title: 'Available', key: 'available' },
    ...(canWrite.value ? [{ title: '', key: 'edit', width: '80px' }] : []),
  ])

  const items = computed(() =>
    inventoryQuery.data.value?.map(item => ({ ...item, available: item.quantity - item.allocated })),
  )

  function getName (item: InventoryItem): string {
    return item.part_name
  }

  function onEdit (item: InventoryItem) {
    editingId.value = item.id
  }
</script>

<template>
  <div :style="{ display: 'flex', flexDirection: 'column', margin: '10px' }">
    <h1 class="text-center">Inventory</h1>

    <v-alert
      v-if="!canRead"
      class="mb-4"
      density="compact"
      type="info"
      variant="tonal"
    >
      {{ userId === null ? 'Select a user who' : 'You' }} needs the {{ INVENTORY_READ }} permission to view inventory.
    </v-alert>

    <template v-else>
      <v-alert
        v-if="!canWrite"
        class="mb-4"
        density="compact"
        type="info"
        variant="tonal"
      >
        Read only: changing counts needs the {{ INVENTORY_WRITE }} permission.
      </v-alert>

      <ThingTable
        :can-create="false"
        :can-delete="false"
        :custom-columns="['edit']"
        :filtered-items="items"
        :get-name
        :headers
        :query="inventoryQuery"
      >
        <template #item.edit="{ item }">
          <v-btn size="small" variant="text" @click="onEdit(item)">
            Edit
          </v-btn>
        </template>
      </ThingTable>
    </template>

    <EditInventoryItemDialog
      v-if="editingId && canWrite"
      :id="editingId"
      :open="true"
      @update:open="editingId = 0"
    />
  </div>
</template>
