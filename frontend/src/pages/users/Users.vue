<script setup lang="ts">
  import type { User } from '@/types/DatabaseTypes'
  import { useQueryClient } from '@tanstack/vue-query'
  import { storeToRefs } from 'pinia'
  import { computed, ref } from 'vue'
  import ThingTable from '@/components/ThingTable.vue'
  import CreateUserDialog from '@/pages/users/CreateUserDialog.vue'
  import EditUserDialog from '@/pages/users/EditUserDialog.vue'
  import { HR_READ, HR_WRITE, useHasPermission, useHrUsersQuery } from '@/queries/DatabaseQueries'
  import { useBackendApiStore } from '@/stores/backendApi'
  import { useCurrentUserStore } from '@/stores/currentUser'
  import { invalidateMembershipQueries } from '@/utils/groupMembership'

  // Viewing needs hr.read; creating, editing and deleting need hr.write (which implies hr.read).
  const userQuery = useHrUsersQuery()
  const canRead = useHasPermission(HR_READ)
  const canWrite = useHasPermission(HR_WRITE)
  const { userId } = storeToRefs(useCurrentUserStore())
  const queryClient = useQueryClient()
  const backendApiStore = useBackendApiStore()
  const editingId = ref<number>(0)
  const headers = computed(() => [
    { title: 'First Name', key: 'first_name' },
    { title: 'Last Name', key: 'last_name' },
    { title: 'Groups', key: 'groups' },
    { title: 'Hired At', key: 'hired_at', isDate: true },
    ...(canWrite.value ? [{ title: '', key: 'edit', width: '80px' }] : []),
  ])

  async function onDelete (id: number) {
    await backendApiStore._delete('/user/' + id)
    invalidateMembershipQueries(queryClient)
  }
  function getName (user: User): string {
    return user.first_name + ' ' + user.last_name
  }

  function onEdit (user: User) {
    editingId.value = user.id
  }
</script>

<template>
  <div :style="{ display: 'flex', flexDirection: 'column', margin: '10px' }">
    <h1 class="text-center">Users</h1>

    <v-alert
      v-if="!canRead"
      class="mb-4"
      density="compact"
      type="info"
      variant="tonal"
    >
      {{ userId === null ? 'Select a user who' : 'You' }} needs the {{ HR_READ }} permission to view users.
    </v-alert>

    <template v-else>
      <v-alert
        v-if="!canWrite"
        class="mb-4"
        density="compact"
        type="info"
        variant="tonal"
      >
        Read only: creating, editing and deleting users needs the {{ HR_WRITE }} permission.
      </v-alert>

      <ThingTable
        :can-create="canWrite"
        :can-delete="canWrite"
        :custom-columns="['edit']"
        :get-name
        :headers
        :query="userQuery"
        @delete="onDelete"
      >
        <template #create-dialog="{ open, close }"><CreateUserDialog
          :model-value="open"
          @update:model-value="close"
        /></template>

        <template #item.edit="{ item }">
          <v-btn size="small" variant="text" @click="onEdit(item)">
            Edit
          </v-btn>
        </template>
      </ThingTable>
    </template>

    <EditUserDialog
      v-if="editingId && canWrite"
      :id="editingId"
      :open="true"
      @update:open="editingId = 0"
    />
  </div>
</template>
