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

  // resources/js/stores/cart.ts

  async function addToCart(productId: number, quantity: number = 1) {
    loading.value = true;
    try {
      const token = localStorage.getItem('auth_token');
      const sessionId = getOrCreateSessionId();
      
      // Формируем тело запроса
      const payload: any = { quantity };
      
      // Добавляем session_id только если пользователь НЕ авторизован
      if (!token) {
        payload.session_id = sessionId;
      }
      
      // Чистый POST запрос без мусора в URL
      const response = await api.post(`/cart/add/${productId}`, payload);
      
      count.value = response.data.cartCount;
      await fetchCart();
    } catch (error: any) {
      console.error('🔴 Ошибка валидации или сервера:', error.response?.data);
      alert(error.response?.data?.message || 'Ошибка добавления в корзину');
    } finally {
      loading.value = false;
    }
  }

  async function updateQuantity(productId: number, newQuantity: number) {
    if (newQuantity < 1) return;
    try {
      const token = localStorage.getItem('auth_token');
      const sessionId = getOrCreateSessionId();
      
      const payload: any = { quantity: newQuantity };
      
      // Добавляем session_id в тело запроса только для гостей
      if (!token) {
        payload.session_id = sessionId;
      }

      await api.put(`/cart/update/${productId}`, payload);
      await fetchCart();
    } catch (error) {
      console.error('Failed to update cart', error);
    }
  }

  async function removeItem(productId: number) {
    try {
      
      const token = localStorage.getItem('auth_token');
      const sessionId = getOrCreateSessionId();
      
      const payload = token ? {} : { session_id: sessionId };
      if (!token) {
        payload.session_id = sessionId;
      }
      console.log(payload,token)
      await api.delete(`/cart/remove/${productId}`, { data: payload });
      await fetchCart();
    } catch (error) {
      console.error('Failed to remove from cart', error);
    }
  }

  return { items, count, totalAmount, loading, fetchCart, addToCart, updateQuantity, removeItem };
});