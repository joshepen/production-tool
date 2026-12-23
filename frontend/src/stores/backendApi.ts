import axios, { type AxiosResponse } from 'axios'
import { defineStore } from 'pinia'
import { useCurrentUserStore } from '@/stores/currentUser'
import { useStatusMessageStore } from '@/stores/statusMessage'

export const useBackendApiStore = defineStore('backend_api', () => {
  const messageStore = useStatusMessageStore()
  const axiosInstance = axios.create({
    baseURL: import.meta.env.VITE_BACKEND_URL ?? 'http://localhost:8001',
  })
  const currentUserStore = useCurrentUserStore()
  axiosInstance.interceptors.request.use(config => {
    if (currentUserStore.userId !== null) {
      config.headers.set('X-User-Id', String(currentUserStore.userId))
    }
    return config
  })
  axiosInstance.interceptors.response.use(
    config => {
      return config
    },
    error => {
      messageStore.displayMessage(
        `Error: ${error.response?.data || `Data request failed for endpoint ${error.response.config.url}.`}`,
        'error',
      )
      return Promise.reject(error)
    },
  )

  async function get (path: string): Promise<AxiosResponse> {
    return await axiosInstance.get(path)
  }

  async function _delete (path: string): Promise<AxiosResponse> {
    return await axiosInstance.delete(path)
  }

  async function post (path: string, data: object): Promise<AxiosResponse> {
    return await axiosInstance.post(path, data)
  }

  async function put (path: string, data: object): Promise<AxiosResponse> {
    return await axiosInstance.put(path, data)
  }
  return { get, _delete, post, put }
})
