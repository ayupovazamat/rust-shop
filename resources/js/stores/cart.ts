import { defineStore } from 'pinia';
import { ref, computed } from 'vue';
import api from '../utils/http';
import { getOrCreateSessionId } from '../utils/telegram';

export const useCartStore = defineStore('cart', () => {
  const items = ref<any[]>([]);
  const count = ref(0);
  const loading = ref(false);

  const totalAmount = computed(() => 
    items.value.reduce((sum, item) => sum + (item.product.price * item.quantity), 0)
  );

  async function fetchCart() {
    loading.value = true;
    try {
      const token = localStorage.getItem('auth_token');
      const sessionId = getOrCreateSessionId();
      
      // Если есть токен, бэкенд определит пользователя по заголовку Authorization.
      // Если нет, передаем session_id в query-параметрах.
      const params = token ? {} : { session_id: sessionId };
      
      const response = await api.get('/cart', { params });
      items.value = response.data.cart || [];
      count.value = response.data.cartCount || 0;
    } catch (error) {
      console.error('Failed to fetch cart', error);
      items.value = [];
      count.value = 0;
    } finally {
      loading.value = false;
    }
  }

  async function addToCart(productId: number, quantity: number = 1) {
    loading.value = true;
    try {
      
      const token = localStorage.getItem('auth_token');
      const sessionId = getOrCreateSessionId();
      const params = token ? {} : { session_id: sessionId };
      const queryString = new URLSearchParams(params).toString();
      const url = queryString ? `/cart/add/${productId}?${queryString}` : `/cart/add/${productId}`;
      
      const response = await api.post(url, { quantity });
      count.value = response.data.cartCount;
      await fetchCart();
    } catch (error: any) {
      alert(error.response?.data?.message || 'Ошибка добавления в корзину');
      console.error(error)
    } finally {
      loading.value = false;
    }
  }

  return { items, count, totalAmount, loading, fetchCart, addToCart };
});