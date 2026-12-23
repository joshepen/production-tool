<script setup lang="ts">
  // One group in the Groups page tree, followed by its child groups when expanded.
  // A group with several parents is rendered once under each of them.
  import type { Group } from '@/types/DatabaseTypes'
  import { computed, inject } from 'vue'
  import { groupTreeKey } from '@/pages/groups/groupTree'

  const props = defineProps<{
    group: Group
    /** Slash-separated ids from the root to this node, e.g. "1/5/7" */
    path: string
    /** Id of the parent this copy is rendered under; 0 for roots */
    parentId: number
    depth: number
  }>()

  const tree = inject(groupTreeKey)!

  const pathIds = computed(() => new Set(props.path.split('/').map(Number)))

  const childGroups = computed(() => {
    const visible = tree.visible.value
    return (tree.children.value.get(props.group.id) ?? [])
      // Skip ids already on the path; the backend rejects cycles, this just keeps rendering finite
      .filter(c => !pathIds.value.has(c.id))
      .filter(c => !visible || visible.has(c.id))
  })

  const open = computed(() =>
    childGroups.value.length > 0
    && (tree.isExpanded(props.path) || (tree.forceOpen.value?.has(props.group.id) ?? false)),
  )

  // Other parents, shown on groups that appear in more than one place
  const otherParents = computed(() =>
    (tree.parents.value.get(props.group.id) ?? []).filter(p => p.id !== props.parentId),
  )
  const alsoInTitle = computed(() => {
    const parents = tree.parents.value.get(props.group.id) ?? []
    if (parents.length < 2) {
      return ''
    }
    return `Also in: ${otherParents.value.map(p => p.name).join(', ')}`
  })
</script>

<template>
  <v-list-item
    :active="group.id === tree.selectedId.value"
    color="indigo-lighten-1"
    :style="{ paddingInlineStart: `${4 + depth * 20}px` }"
    :to="`/groups/${group.id}`"
  >
    <template #prepend>
      <v-btn
        v-if="childGroups.length > 0"
        density="comfortable"
        :icon="open ? 'mdi-chevron-down' : 'mdi-chevron-right'"
        size="small"
        :title="open ? 'Collapse' : 'Expand'"
        variant="text"
        @click.stop.prevent="tree.toggle(path)"
      />

      <div v-else :style="{ width: '36px' }" />

      <v-icon class="me-2" icon="mdi-account-group" size="small" />
    </template>

    <v-list-item-title>{{ group.name }}</v-list-item-title>

    <template #append>
      <v-icon
        v-if="alsoInTitle"
        class="me-1"
        icon="mdi-link-variant"
        size="x-small"
        :title="alsoInTitle"
      />

      <v-chip size="x-small" :title="`${group.member_count ?? 0} direct members`">
        {{ group.member_count ?? 0 }}
      </v-chip>
    </template>
  </v-list-item>

  <template v-if="open">
    <GroupTreeNode
      v-for="child in childGroups"
      :key="child.id"
      :depth="depth + 1"
      :group="child"
      :parent-id="group.id"
      :path="`${path}/${child.id}`"
    />
  </template>
</template>
