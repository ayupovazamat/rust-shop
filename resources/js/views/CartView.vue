<!-- resources/js/views/CartView.vue -->
<template>
  <div class="cart-view">
    <h1>Корзина</h1>

    <div v-if="cartStore.loading" class="loading">Загрузка корзины...</div>
    
    <div v-else-if="cartStore.items.length === 0" class="empty">
      <p>Ваша корзина пуста</p>
      <router-link to="/" class="btn-primary">Перейти в каталог</router-link>
    </div>
    
    <div v-else class="cart-content">
      <div class="cart-items">
        <div v-for="item in cartStore.items" :key="item.id" class="cart-item">
          <div class="item-info">
            <h3>{{ item.product.name }}</h3>
            <p class="price">{{ item.product.price }} ₽ × {{ item.quantity }}</p>
          </div>
          <div class="item-actions">
            <button @click="updateQuantity(item.product.id, item.quantity - 1)" :disabled="item.quantity <= 1">
              −
            </button>
            <span class="quantity">{{ item.quantity }}</span>
            <button @click="updateQuantity(item.product.id, item.quantity + 1)">
              +
            </button>
            <button @click="removeItem(item.product.id)" class="btn-remove">
              Удалить
            </button>
          </div>
        </div>
      </div>

      <div class="cart-summary">
        <div class="total">
          <span>Итого:</span>
          <strong>{{ cartStore.totalAmount }} ₽</strong>
        </div>
        <router-link to="/checkout" class="btn-checkout">
          Оформить заказ
        </router-link>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted } from 'vue';
import { useCartStore } from '../stores/cart';
import api from '../utils/http';

const cartStore = useCartStore();

onMounted(async () => {
  await cartStore.fetchCart();
});

const updateQuantity = async (productId: number, newQuantity: number) => {
  if (newQuantity < 1) return;
  try {
    await api.put(`/cart/update/${productId}`, { quantity: newQuantity });
    await cartStore.fetchCart();
  } catch (error) {
    console.error('Failed to update cart', error);
  }
};

const removeItem = async (productId: number) => {
  try {
    await api.delete(`/cart/remove/${productId}`);
    await cartStore.fetchCart();
  } catch (error) {
    console.error('Failed to remove from cart', error);
  }
};
</script>

<style lang="scss" scoped>
.cart-view {
  h1 {
    font-size: 2rem;
    margin-bottom: 2rem;
  }
}

.loading, .empty {
  text-align: center;
  padding: 3rem;
  color: #999;
  
  .btn-primary {
    display: inline-block;
    margin-top: 1rem;
    padding: 0.75rem 1.5rem;
    background: #007aff;
    color: white;
    text-decoration: none;
    border-radius: 8px;
    font-weight: 600;
    
    &:hover {
      background: #0056b3;
    }
  }
}

.cart-content {
  display: grid;
  grid-template-columns: 1fr 300px;
  gap: 2rem;
  
  @media (max-width: 768px) {
    grid-template-columns: 1fr;
  }
}

.cart-items {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.cart-item {
  background: white;
  padding: 1.5rem;
  border-radius: 12px;
  box-shadow: 0 2px 8px rgba(0,0,0,0.05);
  display: flex;
  justify-content: space-between;
  align-items: center;
  
  .item-info {
    h3 {
      font-size: 1.25rem;
      margin-bottom: 0.5rem;
    }
    
    .price {
      color: #666;
      font-size: 1.1rem;
    }
  }
  
  .item-actions {
    display: flex;
    gap: 0.5rem;
    align-items: center;
    
    button {
      padding: 0.5rem 1rem;
      border: 1px solid #ddd;
      background: white;
      border-radius: 6px;
      cursor: pointer;
      font-size: 1rem;
      transition: all 0.2s;
      
      &:hover:not(:disabled) {
        background: #f5f5f5;
        border-color: #999;
      }
      
      &:disabled {
        opacity: 0.4;
        cursor: not-allowed;
      }
      
      &.btn-remove {
        color: #ff3b30;
        border-color: #ff3b30;
        
        &:hover {
          background: #ff3b30;
          color: white;
        }
      }
    }
    
    .quantity {
      font-size: 1.25rem;
      font-weight: 600;
      min-width: 2rem;
      text-align: center;
    }
  }
}

.cart-summary {
  background: white;
  padding: 2rem;
  border-radius: 12px;
  box-shadow: 0 2px 8px rgba(0,0,0,0.05);
  height: fit-content;
  position: sticky;
  top: 2rem;
  
  .total {
    display: flex;
    justify-content: space-between;
    font-size: 1.5rem;
    margin-bottom: 1.5rem;
    padding-bottom: 1.5rem;
    border-bottom: 2px solid #f0f0f0;
    
    strong {
      color: #007aff;
    }
  }
  
  .btn-checkout {
    display: block;
    width: 100%;
    padding: 1rem;
    background: #007aff;
    color: white;
    text-align: center;
    text-decoration: none;
    border-radius: 8px;
    font-weight: 600;
    font-size: 1.1rem;
    transition: background 0.2s;
    
    &:hover {
      background: #0056b3;
    }
  }
}
</style>