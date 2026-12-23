<script setup lang="ts">
  // Read-only members of a nested group, shown inside a parent group's member list.
  // Each subgroup expands lazily: its members are fetched only when opened.
  import { computed, ref } from 'vue'
  import { useGroupMembersQuery } from '@/queries/DatabaseQueries'
  import { sortMembers } from '@/utils/groupMembership'

  const props = defineProps<{ groupId: number, depth: number }>()

  const membersQuery = useGroupMembersQuery(props.groupId)
  const members = computed(() => sortMembers(membersQuery.data.value ?? []))
  const expanded = ref(new Set<number>())

  function toggle (id: number) {
    if (expanded.value.has(id)) {
      expanded.value.delete(id)
    } else {
      expanded.value.add(id)
    }
  }
</script>

<template>
  <template v-for="member in members" :key="member.id">
    <v-list-item density="compact" :style="{ paddingInlineStart: `${16 + depth * 24}px` }">
      <template #prepend>
        <v-btn
          v-if="member.kind === 'group'"
          :icon="expanded.has(member.id) ? 'mdi-chevron-down' : 'mdi-chevron-right'"
          size="x-small"
          variant="text"
          @click="toggle(member.id)"
        />

        <div v-else :style="{ width: '28px' }" />

        <v-icon
          class="mx-2"
          color="medium-emphasis"
          :icon="member.kind === 'group' ? 'mdi-account-group' : 'mdi-account'"
          size="small"
        />
      </template>

      <v-list-item-title class="text-medium-emphasis">
        <router-link v-if="member.kind === 'group'" class="group-link" :to="`/groups/${member.id}`">
          {{ member.name }}
        </router-link>

        <template v-else>{{ member.name }}</template>
      </v-list-item-title>
    </v-list-item>

    <NestedMembers
      v-if="member.kind === 'group' && expanded.has(member.id)"
      :depth="depth + 1"
      :group-id="member.id"
    />
  </template>

  <v-list-item
    v-if="membersQuery.isSuccess.value && members.length === 0"
    density="compact"
    :style="{ paddingInlineStart: `${16 + depth * 24 + 36}px` }"
    subtitle="No members"
  />
</template>

<style scoped>
  .group-link {
    color: inherit;
    text-decoration: none;
  }

  .group-link:hover {
    text-decoration: underline;
  }
</style>
