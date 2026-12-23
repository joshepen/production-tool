<script setup lang="ts">
  import type { BlueprintPart } from '@/types/DatabaseTypes'
  import { computed } from 'vue'
  import { useBlueprintQuery, usePartQuery, useWorkCenterQuery } from '@/queries/DatabaseQueries'

  // Shows how each needed part is made, down to the bought-in parts. The component nests itself.
  const props = defineProps<{ parts: BlueprintPart[] }>()

  const blueprintQuery = useBlueprintQuery()
  const partQuery = usePartQuery()
  const workCenterQuery = useWorkCenterQuery()

  /** Quantity per part, adding up a part that is used at several steps. */
  const quantities = computed(() => {
    const totals = new Map<number, number>()
    for (const { part_id, quantity } of props.parts) {
      totals.set(part_id, (totals.get(part_id) ?? 0) + quantity)
    }
    return totals
  })

  const rows = computed(() =>
    Array.from(quantities.value, ([part_id, quantity]) => {
      const blueprint = blueprintQuery.data.value?.find(b => b.part_id === part_id)
      const operations = blueprint?.work_center_ids.map(
        id => workCenterQuery.data.value?.find((wc: { id: number }) => wc.id === id)?.name ?? '?',
      )
      return {
        id: part_id,
        name: partQuery.data.value?.find(p => p.id === part_id)?.name ?? '?',
        quantity,
        steps: operations?.join(' → ') ?? 'Bought in',
        parts: blueprint?.parts ?? [],
      }
    }),
  )
</script>

<template>
  <ul :style="{ paddingInlineStart: '20px' }">
    <li v-for="row in rows" :key="row.id">
      {{ row.quantity }} × {{ row.name }}: <span class="text-medium-emphasis">{{ row.steps }}</span>
      <BlueprintTree v-if="row.parts.length > 0" :parts="row.parts" />
    </li>
  </ul>
</template>
