<script setup lang="ts">
  import type { Blueprint, StoredBlueprint } from '@/types/DatabaseTypes'
  import { useQueryClient } from '@tanstack/vue-query'
  import { computed, ref, watch } from 'vue'
  import BlueprintEditor from '@/components/blueprint/BlueprintEditor.vue'
  import { useBackendApiStore } from '@/stores/backendApi'
  import { useStatusMessageStore } from '@/stores/statusMessage'

  // Creates or edits a part together with its blueprint.
  const props = defineProps<{
    /** The part to edit, or 0 to create one. */
    id: number
  }>()
  const model = defineModel<boolean>()

  const backendApiStore = useBackendApiStore()
  const messageStore = useStatusMessageStore()
  const queryClient = useQueryClient()

  const name = ref('')
  const description = ref('')
  const isFinalProduct = ref(false)
  const blueprint = ref<Blueprint>({ parts: [], work_center_ids: [] })
  const isLoaded = ref(false)
  const isSaving = ref(false)

  const needsOperation = computed(
    () => blueprint.value.parts.length > 0 && blueprint.value.work_center_ids.length === 0,
  )
  const isValid = computed(() => isLoaded.value && name.value.trim() !== '' && !needsOperation.value)
  const hint = computed(() => {
    if (needsOperation.value) return 'Add at least one operation: the needed parts have to be put together somewhere.'
    if (blueprint.value.work_center_ids.length > 0) return ''
    return isFinalProduct.value
      ? 'With no operations, ordering this product creates no work orders.'
      : 'With no operations, this part is bought in and gets no work order.'
  })

  async function load () {
    isLoaded.value = false
    name.value = ''
    description.value = ''
    isFinalProduct.value = false
    blueprint.value = { parts: [], work_center_ids: [] }
    if (props.id) {
      const [part, blueprints] = await Promise.all([
        backendApiStore.get(`/part/${props.id}`),
        backendApiStore.get('/blueprints'),
      ])
      name.value = part.data.name
      description.value = part.data.description ?? ''
      isFinalProduct.value = part.data.is_final_product
      const stored = (blueprints.data as StoredBlueprint[]).find(b => b.part_id === props.id)
      if (stored) blueprint.value = { parts: stored.parts, work_center_ids: stored.work_center_ids }
    }
    isLoaded.value = true
  }

  async function save () {
    isSaving.value = true
    try {
      const data = {
        name: name.value.trim(),
        description: description.value.trim() || null,
        is_final_product: isFinalProduct.value,
        blueprint: blueprint.value,
      }
      await (props.id
        ? backendApiStore.put(`/part/${props.id}`, data)
        : backendApiStore.post('/part', data))
      model.value = false
      messageStore.displayMessage(`Successfully ${props.id ? 'updated' : 'created'} part`, 'success')
      // The orders and the inventory show part names, which may have changed.
      const keys = [
        'parts', 'pretty_parts', 'blueprints', 'product_orders', 'work_orders', 'operations', 'inventory_items',
      ]
      for (const key of keys) {
        queryClient.invalidateQueries({ queryKey: [key] })
      }
    } finally {
      isSaving.value = false
    }
  }

  watch(model, open => {
    if (open) load()
  }, { immediate: true })
</script>

<template>
  <v-dialog v-model="model" max-width="95vw" scrollable width="600">
    <v-card>
      <v-card-item>
        <v-card-title>{{ id ? 'Edit' : 'Create' }} Part</v-card-title>
      </v-card-item>

      <v-card-text :style="{ display: 'flex', flexDirection: 'column', gap: '20px' }">
        <v-text-field v-model="name" density="compact" hide-details="auto" label="Part Name" />

        <v-textarea
          v-model="description"
          auto-grow
          density="compact"
          hide-details="auto"
          label="Description"
          rows="2"
        />

        <v-checkbox
          v-model="isFinalProduct"
          density="compact"
          hide-details="auto"
          hint="Final products can be ordered."
          label="Final product"
          persistent-hint
        />

        <BlueprintEditor v-model="blueprint" :part-id="id" />
        <span v-if="hint" class="text-medium-emphasis">{{ hint }}</span>
      </v-card-text>

      <template #actions>
        <v-btn color="indigo-lighten-1" :disabled="!isValid" :loading="isSaving" @click="save">Confirm</v-btn>
        <v-btn color="red-lighten-1" @click="model = false">Cancel</v-btn>
      </template>
    </v-card>
  </v-dialog>
</template>
