<!-- resources/js/views/HomeView.vue -->
<template>
  <div class="home-view">
    <h1>{{ pageTitle }}</h1>
    <p>{{ pageDescription }}</p>

    <div v-if="loading" class="loading">Загрузка товаров...</div>
    
    <div v-else-if="products.length === 0" class="empty">
      Товары не найдены
    </div>
    
    <div v-else class="products-grid">
      <div v-for="product in products" :key="product.id" class="product-card">
        <h3>{{ product.name }}</h3>
        <p class="price">{{ product.price }} ₽</p>
        <button @click="addToCart(product.id)" :disabled="cartStore.loading">
          {{ cartStore.loading ? 'Добавление...' : 'В корзину' }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { useCartStore } from '../stores/cart';
import api from '../utils/http';

const cartStore = useCartStore();

const products = ref<any[]>([]);
const pageTitle = ref('Каталог цифровой валюты | Rust Shop');
const pageDescription = ref('Лучшие предложения цифровой валюты с мгновенной доставкой.');
const loading = ref(true);

// Флаг: была ли уже загружена начальная страница (SSR)
const isInitialLoad = ref(true);

onMounted(async () => {
  // Пытаемся прочитать __INITIAL_STATE__ (для первой загрузки страницы)
  const initialStateEl = document.getElementById('__INITIAL_STATE__');
  const preloadedData = initialStateEl ? JSON.parse(initialStateEl.textContent || '{}') : null;

  if (preloadedData?.products && isInitialLoad.value) {
    // Первая загрузка: используем данные от сервера (SSR)
    products.value = preloadedData.products;
    pageTitle.value = preloadedData.page_title || pageTitle.value;
    pageDescription.value = preloadedData.page_description || pageDescription.value;
    loading.value = false;
    
    // Обновляем meta-теги
    document.title = pageTitle.value;
    const metaDesc = document.querySelector('meta[name="description"]');
    if (metaDesc) metaDesc.setAttribute('content', pageDescription.value);
    
    // Помечаем, что первая загрузка завершена
    isInitialLoad.value = false;
    
    // Удаляем __INITIAL_STATE__ из DOM, чтобы он не мешал при следующих переходах
    initialStateEl?.remove();
  } else {
    // SPA-переход: делаем API-запрос
    try {
      const response = await api.get('/products');
      products.value = response.data.products || [];
      loading.value = false;
    } catch (error) {
      console.error('Failed to load products', error);
      loading.value = false;
    }
  }
});

const addToCart = async (productId: number) => {
  await cartStore.addToCart(productId, 1);
};
</script>

<style lang="scss" scoped>
.home-view {
  h1 {
    font-size: 2rem;
    margin-bottom: 0.5rem;
  }
  
  p {
    color: #666;
    margin-bottom: 2rem;
  }
}

.loading, .empty {
  text-align: center;
  padding: 3rem;
  color: #999;
  font-size: 1.1rem;
}

.products-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
  gap: 1.5rem;
  margin-top: 2rem;
}

.product-card {
  background: white;
  padding: 1.5rem;
  border-radius: 12px;
  box-shadow: 0 2px 8px rgba(0,0,0,0.05);
  text-align: center;
  transition: transform 0.2s, box-shadow 0.2s;
  
  &:hover {
    transform: translateY(-4px);
    box-shadow: 0 4px 12px rgba(0,0,0,0.1);
  }
  
  h3 {
    font-size: 1.25rem;
    margin-bottom: 0.5rem;
  }
  
  .price {
    font-size: 1.5rem;
    font-weight: bold;
    color: #007aff;
    margin: 1rem 0;
  }
  
  button {
    background: #007aff;
    color: white;
    border: none;
    padding: 0.75rem 1.5rem;
    border-radius: 8px;
    cursor: pointer;
    font-weight: 600;
    font-size: 1rem;
    transition: background 0.2s;
    
    &:hover:not(:disabled) {
      background: #0056b3;
    }
    
    &:disabled {
      opacity: 0.6;
      cursor: not-allowed;
    }
  }
}
</style>