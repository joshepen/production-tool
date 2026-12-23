/**
 * router/index.ts
 *
 * Manual routes for ./src/pages/*.vue
 */

// Composables
import { createRouter, createWebHistory } from 'vue-router'
import Groups from '@/pages/groups/Groups.vue'
import Index from '@/pages/index.vue'
import Permissions from '@/pages/permissions/Permissions.vue'
import ProductOrders from '@/pages/product_orders/ProductOrders.vue'
import Products from '@/pages/products/Products.vue'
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
      path: '/products',
      component: Products,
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
  ],
})

export default router
