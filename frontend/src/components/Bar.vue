<script setup lang="ts">
  import { storeToRefs } from 'pinia'
  import { computed, ref } from 'vue'
  import { useDisplay } from 'vuetify'
  import {
    HR_READ,
    INVENTORY_READ,
    OPERATIONS_READ,
    PARTS_READ,
    PERMISSIONS_MANAGE,
    useMeQuery,
    useUserQuery,
  } from '@/queries/DatabaseQueries'
  import { useCurrentUserStore } from '@/stores/currentUser'

  // Treat screens >= 960px as "desktop": the drawer is permanently open there.
  // On smaller screens the drawer collapses into a temporary overlay toggled by
  // the floating menu button in the bottom-left corner.
  const display = useDisplay({ mobileBreakpoint: 'md' })
  const isDesktop = computed(() => display.mdAndUp.value)

  const drawer = ref(isDesktop.value)

  // User selection state, persisted in a cookie by the currentUser store
  const { userId: selectedUser } = storeToRefs(useCurrentUserStore())
  const usersQuery = useUserQuery()

  interface NavSection {
    title: string
    icon: string
    items: { name: string, path: string, icon: string, permission: string | null }[]
  }

  // Navigation sections, each a collapsible group in the v-list. `permission` is
  // the one needed to view the page; null means any selected user can.
  const sections: NavSection[] = [
    {
      title: 'HR',
      icon: 'mdi-badge-account',
      items: [
        { name: 'Users', path: '/users', icon: 'mdi-account', permission: HR_READ },
        { name: 'Groups', path: '/groups', icon: 'mdi-account-group', permission: HR_READ },
      ],
    },
    {
      title: 'Shop',
      icon: 'mdi-hammer-wrench',
      items: [
        { name: 'My Operations', path: '/my_operations', icon: 'mdi-clipboard-account', permission: null },
        { name: 'Parts', path: '/parts', icon: 'mdi-cog-outline', permission: PARTS_READ },
        { name: 'Inventory', path: '/inventory', icon: 'mdi-warehouse', permission: INVENTORY_READ },
      ],
    },
    {
      title: 'Operations',
      icon: 'mdi-factory',
      items: [
        { name: 'Work Orders', path: '/work_orders', icon: 'mdi-format-list-bulleted', permission: OPERATIONS_READ },
        { name: 'WO Operations', path: '/operations', icon: 'mdi-playlist-check', permission: OPERATIONS_READ },
        { name: 'Work Centers', path: '/work_centers', icon: 'mdi-cog', permission: OPERATIONS_READ },
        { name: 'Product Orders', path: '/product_orders', icon: 'mdi-clipboard-list', permission: OPERATIONS_READ },
      ],
    },
    {
      title: 'Admin',
      icon: 'mdi-shield-account',
      items: [
        { name: 'Permissions', path: '/permissions', icon: 'mdi-shield-key', permission: PERMISSIONS_MANAGE },
      ],
    },
  ]

  // Every section starts open
  const openSections = ref(sections.map(section => section.title))

  // Only the pages the selected user can view, without sections left empty
  const meQuery = useMeQuery()
  const visibleSections = computed(() => {
    const permissions = meQuery.data.value?.permissions ?? []
    return sections
      .map(section => ({
        ...section,
        items: section.items.filter(item =>
          item.permission === null ? selectedUser.value !== null : permissions.includes(item.permission),
        ),
      }))
      .filter(section => section.items.length > 0)
  })
</script>

<template>
  <v-navigation-drawer
    :model-value="drawer"
    :permanent="false"
    width="256"
    @update:model-value="drawer = $event"
  >
    <div class="d-flex align-center ga-2 px-4 py-3">
      <v-btn
        aria-label="Toggle navigation"
        color="indigo-lighten-1"
        density="compact"
        icon="mdi-menu-open"
        variant="text"
        @click="drawer = !drawer"
      />

      <span class="text-subtitle-2 text-medium-emphasis">Production Tool</span>
    </div>

    <!-- User selection dropdown -->
    <v-select
      v-if="usersQuery.data"
      v-model="selectedUser"
      class="ma-4"
      clearable
      density="compact"
      hide-details
      item-title="name"
      item-value="id"
      :items="usersQuery.data.value"
      label="Select user"
      :loading="usersQuery.isLoading.value"
      prepend-icon="mdi-account"
      variant="outlined"
    />

    <!-- The default open strategy closes the other sections on navigation -->
    <v-list v-model:opened="openSections" density="compact" nav open-strategy="multiple">
      <v-list-group
        v-for="section in visibleSections"
        :key="section.title"
        color="primary"
        :value="section.title"
      >
        <template #activator="{ props }">
          <v-list-item
            :prepend-icon="section.icon"
            slim
            :title="section.title"
            v-bind="props"
          />
        </template>

        <v-list-item
          v-for="item in section.items"
          :key="item.path"
          :prepend-icon="item.icon"
          slim
          :title="item.name"
          :to="item.path"
        />
      </v-list-group>
    </v-list>
  </v-navigation-drawer>

  <v-btn
    v-if="!drawer"
    aria-label="Open navigation"
    class="ma-4"
    color="indigo-lighten-1"
    location="bottom left"
    position="fixed"
    prepend-icon="mdi-menu"
    style="z-index: 3000"
    @click="drawer = !drawer"
  >
    Menu
  </v-btn>
</template>
