import { createApp } from 'vue';
import { createPinia } from 'pinia';
import App from './App.vue';
import router from './router';

// Инициализация приложения
const app = createApp(App);

// Подключаем хранилище и роутер
app.use(createPinia());
app.use(router);

// Монтируем в #app из app.html
app.mount('#app');