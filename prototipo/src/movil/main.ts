import { tema } from '$lib/estado/tema.svelte';
import { iniciarAccesibilidad } from '$lib/estado/accesibilidad.svelte';
import '@fontsource-variable/bricolage-grotesque/opsz.css';
import '@fontsource/jetbrains-mono/400.css';
import '@fontsource/jetbrains-mono/500.css';
import '../app.css';
import './movil.css';
import { mount } from 'svelte';
import AppMovil from './AppMovil.svelte';

document.documentElement.dataset.theme = tema.actual;
iniciarAccesibilidad();
mount(AppMovil, { target: document.getElementById('app')! });

if ('serviceWorker' in navigator && import.meta.env.PROD) {
  window.addEventListener('load', () => {
    navigator.serviceWorker.register('./sw.js').catch(() => {
      // Registro opcional: en algunos entornos locales no hay contexto seguro.
    });
  });
}
