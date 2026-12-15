import axios from 'axios';

// Генерируем или получаем session_id из localStorage
function getSessionId(): string {
    let sid = localStorage.getItem('rust_shop_session_id');
    if (!sid) {
        // Простая генерация UUID v4
        sid = crypto.randomUUID ? crypto.randomUUID() : 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, function(c) {
            const r = Math.random() * 16 | 0, v = c === 'x' ? r : (r & 0x3 | 0x8);
            return v.toString(16);
        });
        localStorage.setItem('rust_shop_session_id', sid);
    }
    return sid;
}

const api = axios.create({
    // Используем относительные пути! Vite Proxy перехватит их локально, 
    // а на проде Nginx/Rust сам их обработает.
    baseURL: '/api', 
    headers: {
        'Accept': 'application/json',
        'Content-Type': 'application/json',
    }
});

// Перехватчик: добавляем x-session-id к КАЖДОМУ запросу
api.interceptors.request.use((config) => {
    config.headers['x-session-id'] = getSessionId();
    return config;
});

// Перехватчик ошибок для удобной отладки
api.interceptors.response.use(
    (response) => response,
    (error) => {
        console.error('API Error:', error.response?.status, error.response?.data || error.message);
        return Promise.reject(error);
    }
);

export default api;