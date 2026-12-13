// src/utils/http.ts
import axios from 'axios';

const api = axios.create({
  baseURL: import.meta.env.VITE_API_URL || 'http://test.rustshop.ru:8000/api',
  withCredentials: true, // Критически важно для сессионных кук Laravel Rust
  headers: {
    'Content-Type': 'application/json',
    'Accept': 'application/json',
  }
});

// Перехватчик для добавления токена (если бэкенд использует Bearer)
api.interceptors.request.use((config) => {
  const token = localStorage.getItem('auth_token');
  if (token) {
    config.headers.Authorization = `Bearer ${token}`;
  }
  
  // Если это TMA, добавляем initData для дополнительной безопасности
  const tgInitData = window.Telegram?.WebApp?.initData;
  if (tgInitData && !config.headers['X-Telegram-Init-Data']) {
    config.headers['X-Telegram-Init-Data'] = tgInitData;
  }
  
  return config;
});

// Перехватчик для обработки ошибок авторизации
api.interceptors.response.use(
  (response) => response,
  (error) => {
    if (error.response?.status === 401) {
      localStorage.removeItem('auth_token');
      // Можно добавить редирект на логин
    }
    return Promise.reject(error);
  }
);

export default api;