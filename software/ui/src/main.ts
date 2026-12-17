import './lib/theme.css';
import { mount } from 'svelte';
import App from './App.svelte';
import { installGlobalErrorHandlers } from './lib/errors';

installGlobalErrorHandlers();

if (import.meta.env.PROD && typeof navigator !== 'undefined' && 'serviceWorker' in navigator) {
  window.addEventListener('load', () => {
    void navigator.serviceWorker.register('/sw.js').catch(() => undefined);
  });
}

const targetEl = document.getElementById('app');
if (!targetEl) {
  throw new Error('Missing #app root mount element');
}

const app = mount(App, {
  target: targetEl,
});

export default app;
