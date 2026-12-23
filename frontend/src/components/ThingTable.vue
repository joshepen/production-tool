<script setup lang="ts">
  import type { Header } from '@/types/ThingTableTypes'
  import type { UseQueryReturnType } from '@tanstack/vue-query'
  import { computed, ref } from 'vue'
  import DeleteButton from '@/components/DeleteButton.vue'

  const searchValue = ref<string>('')
  const props = withDefaults(defineProps<{
    headers: Header[]
    query: UseQueryReturnType<any[], Error>
    getName: Function
    customColumns?: string[] // which keys get a passthrough slot
    filteredItems?: any[] // override items source (e.g. client-side filter)
    canCreate?: boolean // show the create (plus) button
    canDelete?: boolean // show the delete column
  }>(), { canCreate: true, canDelete: true })
  const headers = computed<Header[]>(() =>
    props.canDelete ? [...props.headers, { key: 'delete', title: '', width: '60px' }] : props.headers,
  )
  const dialogOpen = ref<boolean>(false)
  defineEmits(['delete'])
</script>

<template>
  <div :style="{ display: 'flex', flexDirection: 'column', gap: '12px' }">
    <div :style="{ display: 'flex', alignItems: 'center', gap: '10px', flexWrap: 'wrap' }">
      <slot name="filter" />

      <v-text-field
        v-model="searchValue"
        append-inner-icon="mdi-magnify"
        clearable
        density="compact"
        hide-details="auto"
        placeholder="Search"
        :style="{ width: '260px', flex: 'none' }"
        variant="outlined"
      />

      <v-btn
        v-if="canCreate"
        color="indigo-lighten-1"
        icon="mdi-plus"
        rounded="lg"
        size="small"
        @click="dialogOpen = true"
      />

      <slot name="filter-end" />
    </div>

    <slot :close="() => (dialogOpen = false)" name="create-dialog" :open="dialogOpen" />

    <v-data-table-virtual
      fixed-header
      :headers
      height="450"
      :items="props.filteredItems ?? query.data.value ?? []"
      :search="searchValue"
    >
      <!-- Date / datetime formatting -->
      <template
        v-for="header in headers.filter((h) => h.isDate || h.isDatetime)"
        :key="header.key"
        #[`item.${header.key}`]="{ item }"
      >
        {{
          !item[header.key] ? '—' : header.isDate
            ? new Date(item[header.key]).toDateString()
            : new Date(item[header.key]).toLocaleString(undefined, {
              year: 'numeric',
              month: 'short',
              day: 'numeric',
              hour: '2-digit',
              minute: '2-digit',
            })
        }}
      </template>

      <template v-for="key in customColumns ?? []" :key="key" #[`item.${key}`]="slotProps">
        <slot :name="`item.${key}`" v-bind="slotProps" />
      </template>

      <template #item.delete="thing">
        <DeleteButton :name="getName(thing.item)" @confirm="$emit('delete', thing.item.id)" />
      </template>
    </v-data-table-virtual>
  </div>
</template>
