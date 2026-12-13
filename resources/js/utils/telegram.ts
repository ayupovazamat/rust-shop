// src/utils/telegram.ts
export function isTelegramMiniApp(): boolean {
  return typeof window !== 'undefined' && !!window.Telegram?.WebApp?.initData;
}

export function getTelegramInitData(): string | null {
  return isTelegramMiniApp() ? window.Telegram.WebApp.initData : null;
}

export function initTelegramApp() {
  if (isTelegramMiniApp()) {
    window.Telegram.WebApp.ready();
    window.Telegram.WebApp.expand(); // Разворачиваем на весь экран
    window.Telegram.WebApp.setHeaderColor('#ffffff'); // Белый хедер
  }
}

// Генерация уникального ID сессии для гостевой корзины
export function getOrCreateSessionId(): string {
  let sessionId = localStorage.getItem('guest_session_id');
  if (!sessionId) {
    sessionId = crypto.randomUUID();
    localStorage.setItem('guest_session_id', sessionId);
  }
  return sessionId;
}