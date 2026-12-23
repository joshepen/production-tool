<script setup lang="ts">
  import type { PrettyPart } from '@/types/DatabaseTypes'
  import { useQueryClient } from '@tanstack/vue-query'
  import { storeToRefs } from 'pinia'
  import { computed, ref } from 'vue'
  import BlueprintDialog from '@/components/blueprint/BlueprintDialog.vue'
  import ThingTable from '@/components/ThingTable.vue'
  import { PARTS_READ, PARTS_WRITE, useHasPermission, usePrettyPartQuery } from '@/queries/DatabaseQueries'
  import { useBackendApiStore } from '@/stores/backendApi'
  import { useCurrentUserStore } from '@/stores/currentUser'

  // Viewing needs parts.read; creating, editing and deleting need parts.write (which implies parts.read).
  const partQuery = usePrettyPartQuery()
  const canRead = useHasPermission(PARTS_READ)
  const canWrite = useHasPermission(PARTS_WRITE)
  const { userId } = storeToRefs(useCurrentUserStore())
  const queryClient = useQueryClient()
  const backendApiStore = useBackendApiStore()
  const editingId = ref(0)
  const onlyFinalProducts = ref(false)

  const filteredParts = computed(() => {
    const parts = partQuery.data.value ?? []
    return onlyFinalProducts.value ? parts.filter(part => part.is_final_product) : parts
  })

  const headers = computed(() => [
    { title: 'Part Name', key: 'name' },
    { title: 'Description', key: 'description' },
    { title: 'Final Product', key: 'is_final_product' },
    { title: 'Needed Parts', key: 'needed_parts' },
    { title: 'Operations', key: 'work_centers' },
    ...(canWrite.value ? [{ title: '', key: 'edit', width: '80px' }] : []),
  ])

  async function onDelete (id: number) {
    await backendApiStore._delete(`/part/${id}`)
    for (const key of ['parts', 'pretty_parts', 'blueprints', 'inventory_items']) {
      queryClient.invalidateQueries({ queryKey: [key] })
    }
  }

  function getName (part: PrettyPart): string {
    return part.name
  }
</script>

<template>
  <div :style="{ display: 'flex', flexDirection: 'column', margin: '10px' }">
    <h1 class="text-center">Parts</h1>

    <v-alert
      v-if="!canRead"
      class="mb-4"
      density="compact"
      type="info"
      variant="tonal"
    >
      {{ userId === null ? 'Select a user who has' : 'You need' }} the {{ PARTS_READ }} permission to view parts.
    </v-alert>

    <template v-else>
      <v-alert
        v-if="!canWrite"
        class="mb-4"
        density="compact"
        type="info"
        variant="tonal"
      >
        Read only: creating, editing and deleting parts needs the {{ PARTS_WRITE }} permission.
      </v-alert>

      <ThingTable
        :can-create="canWrite"
        :can-delete="canWrite"
        :custom-columns="['edit', 'is_final_product']"
        :filtered-items="filteredParts"
        :get-name
        :headers
        :query="partQuery"
        @delete="onDelete"
      >
        <template #filter-end>
          <!-- The compact switch's thumb is drawn 6px outside its box; the margin makes up for it -->
          <v-switch
            v-model="onlyFinalProducts"
            color="indigo-lighten-1"
            density="compact"
            hide-details
            label="Final products only"
            :style="{ flex: 'none', marginInlineStart: '6px' }"
          />
        </template>

        <template #create-dialog="{ open, close }">
          <BlueprintDialog :id="0" :model-value="open" @update:model-value="close" />
        </template>

        <template #item.is_final_product="{ item }">
          <v-icon v-if="item.is_final_product" aria-label="Yes" icon="mdi-check" />
        </template>

        <template #item.edit="{ item }">
          <v-btn size="small" variant="text" @click="editingId = item.id">Edit</v-btn>
        </template>
      </ThingTable>
    </template>

    <BlueprintDialog
      v-if="editingId && canWrite"
      :id="editingId"
      :model-value="true"
      @update:model-value="editingId = 0"
    />
  </div>
</template>
