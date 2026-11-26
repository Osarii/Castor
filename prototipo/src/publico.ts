import { tema } from '$lib/estado/tema.svelte';
import { iniciarAccesibilidad } from '$lib/estado/accesibilidad.svelte';
import { mount } from 'svelte';
import '@fontsource-variable/bricolage-grotesque/opsz.css';
import '@fontsource/jetbrains-mono/400.css';
import '@fontsource/jetbrains-mono/500.css';
import './app.css';
import EscuchaPublico from '$lib/modulos/escucha-publico/EscuchaPublico.svelte';

document.documentElement.dataset.theme = tema.actual;
iniciarAccesibilidad();
const app = mount(EscuchaPublico, { target: document.getElementById('app')! });
export default app;
