import { defineStore } from 'pinia'
import { ref, watch } from 'vue'

// Stand-in for real auth: the selected user's id is kept in a cookie and sent
// to the backend as the X-User-Id header (see backendApi.ts).
const COOKIE_NAME = 'selected_user'

function getCookie (name: string): string | null {
  const match = document.cookie.match(new RegExp(`(^|; )${name}=([^;]*)`))
  return match ? match[2]! : null
}

// 30-day expiry, path=/
function setCookie (name: string, value: string | number, days = 30) {
  const date = new Date()
  date.setTime(date.getTime() + days * 24 * 60 * 60 * 1000)
  // eslint-disable-next-line unicorn/no-document-cookie -- plain cookie, no Cookie Store API needed
  document.cookie = `${name}=${value}; expires=${date.toUTCString()};path=/`
}

function readUserId (): number | null {
  const value = getCookie(COOKIE_NAME)
  if (value === null || value === '' || Number.isNaN(Number(value))) {
    return null
  }
  return Number(value)
}

export const useCurrentUserStore = defineStore('current_user', () => {
  const userId = ref<number | null>(readUserId())
  watch(userId, id => setCookie(COOKIE_NAME, id ?? ''))
  return { userId }
})
