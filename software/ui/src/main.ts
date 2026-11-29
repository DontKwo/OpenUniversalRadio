import './lib/theme.css';
import App from './App.svelte';
import { installGlobalErrorHandlers } from './lib/errors';

installGlobalErrorHandlers();

const targetEl = document.getElementById('app');
if (!targetEl) {
  throw new Error('Missing #app root mount element');
}

const app = new App({
  target: targetEl,
});

export default app;
