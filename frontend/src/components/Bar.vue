<script setup lang="ts">
  import { storeToRefs } from 'pinia'
  import { computed, ref } from 'vue'
  import { useDisplay } from 'vuetify'
  import { useUserQuery } from '@/queries/DatabaseQueries'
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

  // Navigation sections, each a collapsible group in the v-list
  const sections = [
    {
      title: 'HR',
      icon: 'mdi-badge-account',
      items: [
        { name: 'Users', path: '/users', icon: 'mdi-account' },
        { name: 'Groups', path: '/groups', icon: 'mdi-account-group' },
      ],
    },
    {
      title: 'Admin',
      icon: 'mdi-shield-account',
      items: [
        { name: 'Permissions', path: '/permissions', icon: 'mdi-shield-key' },
        { name: 'Products', path: '/products', icon: 'mdi-package-variant' },
        { name: 'Product Orders', path: '/product_orders', icon: 'mdi-clipboard-list' },
        { name: 'Work Centers', path: '/work_centers', icon: 'mdi-cog' },
        { name: 'Work Orders', path: '/work_orders', icon: 'mdi-format-list-bulleted' },
      ],
    },
  ]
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

    <v-list density="compact" nav>
      <v-list-group
        v-for="section in sections"
        :key="section.title"
        color="primary"
        :model-value="true"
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
