<!-- resources/js/App.vue -->
<template>
  <div class="app-container">
    <!-- Показываем навигацию только если это НЕ Telegram Mini App -->
    <header v-if="!isTMA" class="app-header">
      <router-link to="/">🏠 Каталог</router-link>
      <router-link to="/cart">🛒 Корзина ({{ cartCount }})</router-link>
    </header>
    
    <main class="app-main">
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
import { isTelegramMiniApp, getTelegramInitData, initTelegramApp } from './utils/telegram';
//import api from './api/client'; // Или './utils/http', в зависимости от того, как у вас назван файл

const isTMA = isTelegramMiniApp();
const cartStore = useCartStore();
const cartCount = computed(() => cartStore.count);

onMounted(async () => {
  // 1. Инициализируем WebApp (безопасно вызывать всегда, внутри функции есть проверка)
  initTelegramApp();

  // 2. АВТОЛОГИН ТОЛЬКО внутри Mini App
  if (isTMA) {
    const initData = getTelegramInitData();
    if (initData && !localStorage.getItem('auth_token')) {
      try {
        const response = await api.post('/telegram/auth', { init_data: initData });
        if (response.data.success && response.data.token) {
          localStorage.setItem('auth_token', response.data.token);
          console.log('✅ Telegram авторизация успешна');
        }
      } catch (error) {
        console.error('❌ TMA Auto-auth failed', error);
      }
    }
  } else {
    console.log('🌐 Открыто в обычном браузере — Telegram авторизация пропущена');
  }

  // 3. Загружаем корзину (гостевую или пользовательскую)
  await cartStore.fetchCart();
});
</script>

<style lang="scss">
body {
  margin: 0;
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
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
    &.router-link-exact-active { color: #007aff; }
  }
}

.app-main {
  flex: 1;
  padding: 2rem;
  max-width: 1200px;
  margin: 0 auto;
  width: 100%;
}

.fade-enter-active, .fade-leave-active { transition: opacity 0.2s ease; }
.fade-enter-from, .fade-leave-to { opacity: 0; }
</style>