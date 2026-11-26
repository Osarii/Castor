import { tema } from '$lib/estado/tema.svelte';
import { mount } from 'svelte';
// Fuentes empaquetadas con la app: funciona sin internet (Windows y Mac)
import '@fontsource-variable/bricolage-grotesque/opsz.css';
import '@fontsource/jetbrains-mono/400.css';
import '@fontsource/jetbrains-mono/500.css';
import '@xyflow/svelte/dist/style.css';
import './app.css';
import App from './App.svelte';

document.documentElement.dataset.theme = tema.actual;
const app = mount(App, { target: document.getElementById('app')! });
export default app;
