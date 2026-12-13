import { createRouter, createWebHistory } from 'vue-router';

// Ленивая загрузка компонентов для оптимизации
const HomeView = () => import('../views/HomeView.vue');
const CartView = () => import('../views/CartView.vue');
const CheckoutView = () => import('../views/CheckoutView.vue');

const routes = [
  { path: '/', name: 'Home', component: HomeView },
  { path: '/cart', name: 'Cart', component: CartView },
  { path: '/checkout', name: 'Checkout', component: CheckoutView },
];

const router = createRouter({
  history: createWebHistory(),
  routes,
});

export default router;