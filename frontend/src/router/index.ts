/**
 * router/index.ts
 *
 * Manual routes for ./src/pages/*.vue
 */

// Composables
import { createRouter, createWebHistory } from 'vue-router'
import Groups from '@/pages/groups/Groups.vue'
import Index from '@/pages/index.vue'
import Inventory from '@/pages/inventory/Inventory.vue'
import MyOperations from '@/pages/my_operations/MyOperations.vue'
import Operations from '@/pages/operations/Operations.vue'
import Parts from '@/pages/parts/Parts.vue'
import Permissions from '@/pages/permissions/Permissions.vue'
import ProductOrders from '@/pages/product_orders/ProductOrders.vue'
import Users from '@/pages/users/Users.vue'
import WorkCenters from '@/pages/work_centers/WorkCenters.vue'
import AllWorkOrders from '@/pages/work_orders/AllWorkOrders.vue'
import WorkOrders from '@/pages/work_orders/WorkOrders.vue'

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    {
      path: '/',
      component: Index,
    },
    {
      path: '/users',
      component: Users,
    },
    {
      path: '/groups',
      component: Groups,
    },
    {
      path: '/groups/:id',
      component: Groups,
    },
    {
      path: '/permissions',
      component: Permissions,
    },
    {
      path: '/inventory',
      component: Inventory,
    },
    {
      path: '/parts',
      component: Parts,
    },
    {
      path: '/product_orders',
      component: ProductOrders,
    },
    {
      path: '/work_centers',
      component: WorkCenters,
    },
    {
      path: '/work_orders',
      component: AllWorkOrders,
    },
    {
      path: '/work_orders/:productOrderId',
      component: WorkOrders,
    },
    {
      path: '/my_operations',
      component: MyOperations,
    },
    {
      path: '/operations',
      component: Operations,
    },
  ],
})

export default router
