<!-- src/views/CheckoutView.vue -->
<template>
  <div class="checkout-container">
    <h2>Оформление заказа</h2>

    <!-- Этап 1: Ввод контактных данных -->
    <div v-if="step === 1" class="form-step">
      <div class="form-group">
        <label>Email или Телефон</label>
        <input v-model="form.contact" type="text" placeholder="+7... или mail@example.com" required />
      </div>
      
      <div class="form-group">
        <label>Адрес доставки (необязательно)</label>
        <textarea v-model="form.shipping_address" rows="3"></textarea>
      </div>

      <div class="form-group">
        <label>Способ оплаты</label>
        <select v-model="form.payment_method">
          <option value="card">Банковская карта</option>
          <option value="crypto">Криптовалюта</option>
        </select>
      </div>

      <button @click="initiateCheckout" :disabled="isLoading" class="btn-primary">
        {{ isLoading ? 'Отправка...' : 'Получить код подтверждения' }}
      </button>
    </div>

    <!-- Этап 2: Ввод 2FA кода -->
    <div v-else-if="step === 2" class="form-step">
      <p class="info-text">Мы отправили 6-значный код на {{ form.contact }}</p>
      
      <div class="form-group">
        <label>Код подтверждения</label>
        <input v-model="verifyForm.code" type="text" maxlength="6" placeholder="000000" class="code-input" />
      </div>

      <button @click="verifyCheckout" :disabled="isLoading" class="btn-primary">
        {{ isLoading ? 'Проверка...' : 'Подтвердить и оплатить' }}
      </button>
      
      <button @click="step = 1" class="btn-secondary">Назад</button>
    </div>

    <!-- Этап 3: Успех -->
    <div v-else-if="step === 3" class="success-step">
      <h3>✅ Заказ успешно создан!</h3>
      <p>Номер заказа: <strong>{{ orderData?.order_number }}</strong></p>
      <p>Сумма: <strong>{{ orderData?.total_amount }} ₽</strong></p>
      <router-link to="/" class="btn-primary">Вернуться в магазин</router-link>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { useRouter } from 'vue-router';
import api from '../utils/http';
import { getOrCreateSessionId } from '../utils/telegram';
import { useCartStore } from '../stores/cart';

const router = useRouter();
const cartStore = useCartStore();

const step = ref(1);
const isLoading = ref(false);
const userId = ref<number | null>(null);
const orderData = ref<any>(null);

const form = ref({
  contact: '',
  shipping_address: '',
  payment_method: 'card'
});

const verifyForm = ref({
  code: ''
});

async function initiateCheckout() {
  if (!form.value.contact) return alert('Введите Email или телефон');
  
  isLoading.value = true;
  try {
    const sessionId = getOrCreateSessionId();
    const response = await api.post('/checkout/initiate', {
      ...form.value,
      session_id: sessionId
    });
    
    userId.value = response.data.user_id;
    step.value = 2; // Переходим к вводу кода
  } catch (error: any) {
    alert(error.response?.data?.message || 'Ошибка инициации заказа');
  } finally {
    isLoading.value = false;
  }
}

async function verifyCheckout() {
  if (verifyForm.value.code.length !== 6) return alert('Введите 6-значный код');
  if (!userId.value) return;

  isLoading.value = true;
  try {
    const sessionId = getOrCreateSessionId();
    const response = await api.post('/checkout/verify', {
      user_id: userId.value,
      code: verifyForm.value.code,
      session_id: sessionId,
      shipping_address: form.value.shipping_address,
      payment_method: form.value.payment_method
    });

    // Сохраняем новый токен авторизации (пользователь теперь полноценно вошел в систему)
    if (response.data.token) {
      localStorage.setItem('auth_token', response.data.token);
    }

    orderData.value = response.data.order;
    
    // Очищаем корзину на фронтенде, так как бэкенд уже удалил её
    cartStore.items = [];
    cartStore.count = 0;
    
    step.value = 3; // Показываем успех
  } catch (error: any) {
    alert(error.response?.data?.message || 'Неверный код или ошибка сервера');
  } finally {
    isLoading.value = false;
  }
}
</script>

<style lang="scss" scoped>
.checkout-container {
  max-width: 500px;
  margin: 2rem auto;
  padding: 2rem;
  background: #f9f9f9;
  border-radius: 12px;
  box-shadow: 0 4px 6px rgba(0,0,0,0.05);

  .form-group {
    margin-bottom: 1.5rem;
    
    label {
      display: block;
      margin-bottom: 0.5rem;
      font-weight: 600;
      color: #333;
    }

    input, textarea, select {
      width: 100%;
      padding: 0.75rem;
      border: 1px solid #ddd;
      border-radius: 8px;
      font-size: 1rem;
      transition: border-color 0.2s;

      &:focus {
        outline: none;
        border-color: #24A1DE; // Telegram blue
      }
    }

    .code-input {
      font-size: 1.5rem;
      letter-spacing: 0.5rem;
      text-align: center;
    }
  }

  .btn-primary, .btn-secondary {
    width: 100%;
    padding: 1rem;
    border: none;
    border-radius: 8px;
    font-size: 1rem;
    font-weight: 600;
    cursor: pointer;
    margin-bottom: 1rem;
    transition: opacity 0.2s;

    &:disabled {
      opacity: 0.6;
      cursor: not-allowed;
    }
  }

  .btn-primary {
    background: #24A1DE;
    color: white;
  }

  .btn-secondary {
    background: #e0e0e0;
    color: #333;
  }

  .info-text {
    color: #666;
    margin-bottom: 1.5rem;
    text-align: center;
  }

  .success-step {
    text-align: center;
    
    h3 { color: #28a745; margin-bottom: 1rem; }
    p { margin: 0.5rem 0; font-size: 1.1rem; }
  }
}
</style>