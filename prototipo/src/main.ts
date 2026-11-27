import { tema } from '$lib/estado/tema.svelte';
import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';

document.documentElement.dataset.theme = tema.actual;
const app = mount(App, { target: document.getElementById('app')! });
export default app;
