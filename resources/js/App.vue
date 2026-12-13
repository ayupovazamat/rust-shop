<template>
  <div class="app-container">
    <!-- Показываем навигацию только если это НЕ Telegram Mini App -->
    <header v-if="!isTMA" class="app-header">
      <router-link to="/">🏠 Каталог</router-link>
      <router-link to="/cart">🛒 Корзина ({{ cartCount }})</router-link>
    </header>
    
    <main class="app-main">
      <!-- Сюда будут подгружаться страницы из папки views/ -->
      <router-view v-slot="{ Component }">
        <transition name="fade" mode="out-in">
          <component :is="Component" />
        </transition>
      </router-view>
    </main>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted } from 'vue';
import { useCartStore } from './stores/cart';

// Простая проверка на TMA
const isTMA = typeof window !== 'undefined' && !!window.Telegram?.WebApp?.initData;

const cartStore = useCartStore();
const cartCount = computed(() => cartStore.count);

onMounted(() => {
  if (isTMA) {
    window.Telegram.WebApp.ready();
    window.Telegram.WebApp.expand();
  }
  // Загружаем корзину при старте, если есть токен
  if (localStorage.getItem('auth_token')) {
    cartStore.fetchCart();
  }
});
</script>

<style lang="scss">
// Глобальные стили
body {
  margin: 0;
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, sans-serif;
  background-color: #f5f5f7;
  color: #1d1d1f;
}

.app-container {
  min-height: 100vh;
  display: flex;
  flex-direction: column;
}

.app-header {
  background: #ffffff;
  padding: 1rem 2rem;
  box-shadow: 0 1px 3px rgba(0,0,0,0.1);
  display: flex;
  gap: 2rem;
  
  a {
    text-decoration: none;
    color: #1d1d1f;
    font-weight: 600;
    &.router-link-exact-active {
      color: #007aff;
    }
  }
}

.app-main {
  flex: 1;
  padding: 2rem;
  max-width: 1200px;
  margin: 0 auto;
  width: 100%;
}

// Анимация переходов между страницами
.fade-enter-active, .fade-leave-active {
  transition: opacity 0.2s ease;
}
.fade-enter-from, .fade-leave-to {
  opacity: 0;
}
</style>