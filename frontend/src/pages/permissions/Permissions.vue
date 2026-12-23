<script setup lang="ts">
  // Lists every permission with the users and groups it is granted to directly.
  // Grants are inherited through nested groups (see the Effective view on the
  // groups page). Viewing, granting and revoking all need permissions.manage.
  import type { Member, Permission, PermissionGrant } from '@/types/DatabaseTypes'
  import { useQueryClient } from '@tanstack/vue-query'
  import { storeToRefs } from 'pinia'
  import { computed, ref } from 'vue'
  import {
    PERMISSIONS_MANAGE,
    useGroupQuery,
    useHasPermission,
    usePermissionsQuery,
    useUserQuery,
  } from '@/queries/DatabaseQueries'
  import { useBackendApiStore } from '@/stores/backendApi'
  import { useCurrentUserStore } from '@/stores/currentUser'
  import { sortMembers } from '@/utils/groupMembership'

  const ADMIN_GROUP_ID = 1

  const backendApiStore = useBackendApiStore()
  const queryClient = useQueryClient()
  const permissionsQuery = usePermissionsQuery()
  const { userId } = storeToRefs(useCurrentUserStore())
  const usersQuery = useUserQuery()
  const groupQuery = useGroupQuery()

  const canManage = useHasPermission(PERMISSIONS_MANAGE)

  const principals = computed<Member[]>(() =>
    sortMembers([
      ...(groupQuery.data.value ?? []).map(g => ({ id: g.id, kind: 'group' as const, name: g.name })),
      ...(usersQuery.data.value ?? []).map(u => ({ id: u.id, kind: 'user' as const, name: `${u.first_name} ${u.last_name}` })),
    ]),
  )

  // Picker selection per permission id
  const toGrant = ref<Record<number, number | null>>({})
  const busy = ref(false)

  function choicesFor (permission: Permission) {
    const granted = new Set(permission.grants.map(g => g.principal_id))
    return principals.value.filter(p => !granted.has(p.id))
  }

  // The backend refuses this revoke too; hiding the close button just makes it clear.
  function isLocked (permission: Permission, grant: PermissionGrant) {
    return permission.name === PERMISSIONS_MANAGE && grant.principal_id === ADMIN_GROUP_ID
  }

  // 'me' first: after revoking your own access the list must not be fetched again.
  async function refresh () {
    await queryClient.invalidateQueries({ queryKey: ['me'] })
    queryClient.invalidateQueries({ queryKey: ['permissions'] })
  }

  async function grant (permission: Permission) {
    const principalId = toGrant.value[permission.id]
    if (!principalId) {
      return
    }
    busy.value = true
    try {
      await backendApiStore.post(`/permission/${permission.id}/grant`, { principal_id: principalId })
      toGrant.value[permission.id] = null
    } catch {
      // shown by the backendApi interceptor
    } finally {
      busy.value = false
      refresh()
    }
  }

  async function revoke (permission: Permission, grant: PermissionGrant) {
    busy.value = true
    try {
      await backendApiStore._delete(`/permission/${permission.id}/grant/${grant.principal_id}`)
    } catch {
      // shown by the backendApi interceptor
    } finally {
      busy.value = false
      refresh()
    }
  }
</script>

<template>
  <div>
    <h1 :style="{ margin: '10px 10px 4px' }">Permissions</h1>

    <v-divider />

    <div class="pa-4" :style="{ maxWidth: '900px' }">
      <v-alert
        v-if="!canManage"
        class="mb-4"
        density="compact"
        type="info"
        variant="tonal"
      >
        {{ userId === null ? 'Select a user who has' : 'You need' }} the {{ PERMISSIONS_MANAGE }} permission to view and change permissions.
      </v-alert>

      <v-progress-linear v-if="permissionsQuery.isLoading.value" indeterminate />

      <div
        v-for="permission in canManage ? permissionsQuery.data.value ?? [] : []"
        :key="permission.id"
        class="border-b py-4"
      >
        <div class="text-subtitle-1 font-weight-medium">{{ permission.name }}</div>
        <div class="text-body-2 text-medium-emphasis mb-2">{{ permission.description }}</div>

        <div class="d-flex flex-wrap align-center ga-2">
          <v-chip
            v-for="g in permission.grants"
            :key="g.principal_id"
            :closable="!isLocked(permission, g)"
            :disabled="busy"
            :prepend-icon="g.kind === 'group' ? 'mdi-account-group' : 'mdi-account'"
            size="small"
            :to="g.kind === 'group' ? `/groups/${g.principal_id}` : undefined"
            @click:close="revoke(permission, g)"
          >
            {{ g.name }}
          </v-chip>

          <span v-if="permission.grants.length === 0" class="text-body-2 text-disabled">
            not granted
          </span>
        </div>

        <div class="d-flex align-center ga-2 mt-3" :style="{ maxWidth: '420px' }">
          <v-autocomplete
            v-model="toGrant[permission.id]"
            density="compact"
            hide-details
            item-title="name"
            item-value="id"
            :items="choicesFor(permission)"
            placeholder="Grant to user or group"
            variant="outlined"
          >
            <template #item="{ props, item }">
              <v-list-item
                v-bind="props"
                :prepend-icon="item.kind === 'group' ? 'mdi-account-group' : 'mdi-account'"
              />
            </template>
          </v-autocomplete>

          <v-btn
            color="indigo-lighten-1"
            :disabled="!toGrant[permission.id] || busy"
            @click="grant(permission)"
          >
            Grant
          </v-btn>
        </div>
      </div>
    </div>
  </div>
</template>
