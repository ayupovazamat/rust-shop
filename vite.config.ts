import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';
import path from 'path';

export default defineConfig({
    lint: {
        ignorePatterns: ['public/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**'],
    },
    resolve: {
        alias: {
            '@': path.resolve(__dirname, './resources/js'),
        },
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: ['resources/css/app.scss', 'resources/js/app.ts'],
            refresh: ['resources/views/**', 'resources/js/**'],
            detectTls: false,
        }),
        vue(),
    ]),
    server: {
        host: 'test.rustshop.ru', // Теперь это заработает, если домен есть в hosts
        port: 5173,
        strictPort: false,
        // МАГИЯ ЗДЕСЬ: Проксируем все API-запросы на Rust-бэкенд
        proxy: {
            '/api': {
                target: 'http://test.rustshop.ru:8000',
                changeOrigin: true,
                secure: false,
            },
            '/storage': {
                target: 'http://test.rustshop.ru:8000',
                changeOrigin: true,
            }
        },
        watch: { 
            ignored: ['**/storage/**', '**/target/**', '**/database/schema/**'] 
        },
    },
});