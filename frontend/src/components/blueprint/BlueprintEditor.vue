<script setup lang="ts">
  import type { Blueprint, BlueprintPart } from '@/types/DatabaseTypes'
  import { computed } from 'vue'
  import BlueprintTree from '@/components/blueprint/BlueprintTree.vue'
  import { useBlueprintQuery, usePartQuery, useWorkCenterQuery } from '@/queries/DatabaseQueries'

  const props = defineProps<{
    /** The part being edited, or 0 for a new part. */
    partId: number
  }>()
  const blueprint = defineModel<Blueprint>({ required: true })

  const blueprintQuery = useBlueprintQuery()
  const partQuery = usePartQuery()
  const workCenterQuery = useWorkCenterQuery()

  /** The edited part and every part that needs it, directly or through others: needing one would be a cycle. */
  const cyclicPartIds = computed(() => {
    const ids = new Set<number>()
    if (!props.partId) return ids
    const pending = [props.partId]
    while (pending.length > 0) {
      const id = pending.pop()!
      if (ids.has(id)) continue
      ids.add(id)
      for (const other of blueprintQuery.data.value ?? []) {
        if (other.parts.some(p => p.part_id === id)) pending.push(other.part_id)
      }
    }
    return ids
  })

  /** The steps as choices for where a part is used. */
  const steps = computed(() =>
    blueprint.value.work_center_ids.map((id, index) => ({
      title: `${index + 1}. ${workCenterName(id)}`,
      value: index + 1,
    })),
  )

  /** Parts that aren't listed at every step yet. */
  const availableParts = computed(() =>
    (partQuery.data.value ?? []).filter(part => !cyclicPartIds.value.has(part.id) && firstFreeStep(part.id)),
  )

  function partName (id: number): string {
    return partQuery.data.value?.find(p => p.id === id)?.name ?? '?'
  }

  function workCenterName (id: number): string {
    return workCenterQuery.data.value?.find((wc: { id: number }) => wc.id === id)?.name ?? '?'
  }

  function isUsedAt (id: number, step: number): boolean {
    return blueprint.value.parts.some(p => p.part_id === id && p.step_order === step)
  }

  /** The first step the part isn't listed at. Without any steps yet, parts go to step 1. */
  function firstFreeStep (id: number): number | undefined {
    const count = Math.max(blueprint.value.work_center_ids.length, 1)
    return Array.from({ length: count }, (_, i) => i + 1).find(step => !isUsedAt(id, step))
  }

  /** The steps a listed part can be moved to: a part is listed at most once per step. */
  function stepChoices (part: BlueprintPart) {
    return steps.value.filter(step => step.value === part.step_order || !isUsedAt(part.part_id, step.value))
  }

  function update (changes: Partial<Blueprint>) {
    blueprint.value = { ...blueprint.value, ...changes }
  }

  function addPart (id: number | null) {
    const step_order = id && firstFreeStep(id)
    if (step_order) update({ parts: [...blueprint.value.parts, { part_id: id, step_order, quantity: 1 }] })
  }

  function changePart (index: number, changes: Partial<BlueprintPart>) {
    update({ parts: blueprint.value.parts.map((p, i) => (i === index ? { ...p, ...changes } : p)) })
  }

  function removePart (index: number) {
    update({ parts: blueprint.value.parts.filter((_, i) => i !== index) })
  }

  function addOperation (id: number | null) {
    if (id) update({ work_center_ids: [...blueprint.value.work_center_ids, id] })
  }

  /** Swaps a step with the one before it. Their parts move with them. */
  function moveOperationUp (index: number) {
    const ids = [...blueprint.value.work_center_ids]
    const [moved] = ids.splice(index, 1)
    ids.splice(index - 1, 0, moved!)
    const newStep = new Map([[index, index + 1], [index + 1, index]])
    update({
      work_center_ids: ids,
      parts: blueprint.value.parts.map(p => ({ ...p, step_order: newStep.get(p.step_order) ?? p.step_order })),
    })
  }

  /** Removes a step. Its parts move to the step that takes its place, or to the last one. */
  function removeOperation (index: number) {
    const ids = blueprint.value.work_center_ids.filter((_, i) => i !== index)
    const parts: BlueprintPart[] = []
    for (const part of blueprint.value.parts) {
      const shifted = part.step_order > index + 1 ? part.step_order - 1 : part.step_order
      const step_order = Math.max(Math.min(shifted, ids.length), 1)
      const same = parts.find(p => p.part_id === part.part_id && p.step_order === step_order)
      if (same) same.quantity += part.quantity
      else parts.push({ ...part, step_order })
    }
    update({ work_center_ids: ids, parts })
  }
</script>

<template>
  <div :style="{ display: 'flex', flexDirection: 'column', gap: '20px', width: '100%' }">
    <section>
      <h3 class="text-subtitle-1">Operations, in order</h3>

      <div
        v-for="(id, index) in blueprint.work_center_ids"
        :key="index"
        :style="{ display: 'flex', alignItems: 'center', gap: '10px' }"
      >
        <span :style="{ flex: 1 }">{{ index + 1 }}. {{ workCenterName(id) }}</span>

        <v-btn
          :aria-label="`Move step ${index + 1} up`"
          :disabled="index === 0"
          icon="mdi-arrow-up"
          size="small"
          variant="text"
          @click="moveOperationUp(index)"
        />

        <v-btn
          :aria-label="`Remove step ${index + 1}`"
          icon="mdi-close"
          size="small"
          variant="text"
          @click="removeOperation(index)"
        />
      </div>

      <v-autocomplete
        density="compact"
        hide-details
        item-title="name"
        item-value="id"
        :items="workCenterQuery.data.value ?? []"
        label="Add an operation"
        :model-value="null"
        @update:model-value="addOperation"
      />
    </section>

    <section>
      <h3 class="text-subtitle-1">Needed parts</h3>

      <div
        v-for="(part, index) in blueprint.parts"
        :key="index"
        class="my-2"
        :style="{ display: 'flex', alignItems: 'center', gap: '10px' }"
      >
        <span :style="{ flex: 1 }">{{ partName(part.part_id) }}</span>

        <v-select
          v-if="steps.length > 0"
          density="compact"
          hide-details
          :items="stepChoices(part)"
          label="Used at step"
          :max-width="190"
          :model-value="part.step_order"
          @update:model-value="(step_order) => changePart(index, { step_order })"
        />

        <v-number-input
          control-variant="stacked"
          density="compact"
          hide-details
          label="Quantity"
          :max-width="110"
          :min="1"
          :model-value="part.quantity"
          @update:model-value="(quantity) => changePart(index, { quantity: quantity ?? 1 })"
        />

        <v-btn
          :aria-label="`Remove ${partName(part.part_id)}`"
          icon="mdi-close"
          size="small"
          variant="text"
          @click="removePart(index)"
        />
      </div>

      <v-autocomplete
        density="compact"
        hide-details
        item-title="name"
        item-value="id"
        :items="availableParts"
        label="Add a part"
        :model-value="null"
        no-data-text="No other parts to add"
        @update:model-value="addPart"
      />
    </section>

    <section v-if="blueprint.parts.length > 0">
      <h3 class="text-subtitle-1">How the needed parts are made</h3>
      <BlueprintTree :parts="blueprint.parts" />
    </section>
  </div>
</template>
