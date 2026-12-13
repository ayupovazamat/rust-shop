/// <reference types="vite/client" />
interface Window {
  Telegram?: {
    WebApp: {
      initData: string;
      ready: () => void;
      expand: () => void;
      setHeaderColor: (color: string) => void;
    };
  };
}