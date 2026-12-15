// resources/js/utils/telegram.ts

/**
 * Универсальный генератор UUID v4.
 * Работает и в HTTPS (через crypto.randomUUID), и в HTTP (через fallback).
 */
function generateUUID(): string {
  // 1. Пробуем нативный метод (работает только в Secure Context: HTTPS или localhost)
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return crypto.randomUUID();
  }
  
  // 2. Fallback через crypto.getRandomValues (работает почти везде)
  if (typeof crypto !== 'undefined' && typeof crypto.getRandomValues === 'function') {
    return 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, (c) => {
      const r = (crypto.getRandomValues(new Uint8Array(1))[0] % 16);
      const v = c === 'x' ? r : (r & 0x3 | 0x8);
      return v.toString(16);
    });
  }
  
  // 3. Крайний fallback через Math.random (работает ВЕЗДЕ, включая старый HTTP)
  return 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, (c) => {
    const r = (Math.random() * 16) | 0;
    const v = c === 'x' ? r : (r & 0x3 | 0x8);
    return v.toString(16);
  });
}

/**
 * Строгая проверка: запущено ли приложение ВНУТРИ Telegram WebView.
 * Простого наличия initData недостаточно (он может быть в ссылке), 
 * поэтому проверяем наличие специфичных свойств WebApp.
 */
export function isTelegramMiniApp(): boolean {
  if (typeof window === 'undefined' || !window.Telegram?.WebApp) {
    return false;
  }
  
  const tg = window.Telegram.WebApp;
  // Если есть initData, И определен colorScheme, И определен platform -> это точно Mini App
  return !!(tg.initData && tg.colorScheme && tg.platform);
}

export function getTelegramInitData(): string | null {
  return isTelegramMiniApp() ? window.Telegram.WebApp.initData : null;
}

export function initTelegramApp() {
  if (isTelegramMiniApp()) {
    window.Telegram.WebApp.ready();
    window.Telegram.WebApp.expand(); // Разворачиваем на весь экран
    window.Telegram.WebApp.setHeaderColor('#ffffff');
  }
}

/**
 * Получает или создаёт уникальный session_id для гостевой корзины
 */
export function getOrCreateSessionId(): string {
  let sessionId = localStorage.getItem('guest_session_id');
  if (!sessionId) {
    sessionId = generateUUID(); // <-- Используем безопасную функцию
    localStorage.setItem('guest_session_id', sessionId);
  }
  return sessionId;
}