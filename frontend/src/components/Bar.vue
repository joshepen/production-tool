<script setup lang="ts">
import { computed, ref, watch, onMounted, watchEffect } from 'vue'
import { useDisplay } from 'vuetify'
import { useUserQuery } from '@/queries/DatabaseQueries'
import { useBackendApiStore } from '@/stores/backendApi'

// Treat screens >= 960px as "desktop": the drawer is permanently open there.
// On smaller screens the drawer collapses into a temporary overlay toggled by
// the floating menu button in the bottom-left corner.
const display = useDisplay({ mobileBreakpoint: 'md' })
const isDesktop = computed(() => display.mdAndUp.value)

const drawer = ref(isDesktop.value)

// User selection state
const selectedUser = ref<number | null>(null)
const usersQuery = useUserQuery()
const backendApiStore = useBackendApiStore()

// Cookie-based user persistence
const COOKIE_NAME = 'selected_user'

// Read user ID from cookie (always runs in browser)
function getCookie(name: string): string | null {
  const match = document.cookie.match(
    new RegExp(`(^|; )${name}=([^;]*)`)
  )
  return match ? match[2] : null
}

// Write user ID to cookie (30-day expiry, path=/)
function setCookie(name: string, value: string | number, days: number = 30): void {
  const date = new Date()
  date.setTime(date.getTime() + days * 24 * 60 * 60 * 1000)
  const expires = '; expires=' + date.toUTCString()
  document.cookie = `${name}=${value}${expires};path=/`
}

// Initialize from cookie on mount and persist changes via watchEffect
onMounted(() => {
  // Read cookie and set initial value
  const cookieVal = getCookie(COOKIE_NAME)
  if (cookieVal !== null && cookieVal !== '' && !isNaN(Number(cookieVal))) {
    selectedUser.value = Number(cookieVal)
  }
  // Use watchEffect to persist selectedUser changes to cookie
  watchEffect(() => {
    const val = selectedUser.value
    setCookie(COOKIE_NAME, val ?? '')
  })
})

// Navigation menu items for the v-list
const items = [
  { name: 'Users', path: '/users', icon: 'mdi-account-group' },
  { name: 'Departments', path: '/departments', icon: 'mdi-domain' },
  { name: 'Products', path: '/products', icon: 'mdi-package-variant' },
  { name: 'Product Orders', path: '/product_orders', icon: 'mdi-clipboard-list' },
  { name: 'Work Centers', path: '/work_centers', icon: 'mdi-cog' },
  { name: 'Work Orders', path: '/work_orders', icon: 'mdi-format-list-bulleted' },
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
        icon="mdi-menu-open"
        color="indigo-lighten-1"
        variant="text"
        density="compact"
        aria-label="Toggle navigation"
        @click="drawer = !drawer"
      />
      <span class="text-subtitle-2 text-medium-emphasis">Production Tool</span>
    </div>

    <!-- User selection dropdown -->
    <v-select
      v-if="usersQuery.data"
      v-model="selectedUser"
      label="Select user"
      prepend-icon="mdi-account"
      variant="outlined"
      density="compact"
      :loading="usersQuery.isLoading.value"
      :items="usersQuery.data.value"
      item-title="name"
      item-value="id"
      hide-details
      class="ma-4"
    />

    <v-list density="compact" nav>
      <v-list-group color="primary" :model-value="true">
        <template #activator="{ props }">
          <v-list-item
	    slim
            prepend-icon="mdi-shield-account"
            title="Admin"
            v-bind="props"
          />
        </template>
        <v-list-item
          v-for="item in items"
          :key="item.path"
          :prepend-icon="item.icon"
          :title="item.name"
          :to="item.path"
	  slim
        />
      </v-list-group>
    </v-list>
  </v-navigation-drawer>

  <v-btn
    v-if="!drawer"
    prepend-icon="mdi-menu"
    color="indigo-lighten-1"
    location="bottom left"
    position="fixed"
    class="ma-4"
    style="z-index: 3000"
    aria-label="Open navigation"
    @click="drawer = !drawer"
  >
    Menu
  </v-btn>
</template>
