<script lang="ts">
  import '@fontsource/barlow-condensed/600.css';
  import '@fontsource/barlow-condensed/700.css';
  import '@fontsource/dm-sans/400.css';
  import '@fontsource/dm-sans/500.css';
  import '@fontsource/dm-sans/600.css';
  import '@fontsource/dm-sans/700.css';
  import '../../src/app.css';
  import { iniciarAccesibilidad } from '../../src/lib/estado/accesibilidad.svelte';
  import { authFde } from '../../src/lib/estado/authEscritorio.svelte';
  import { chats, proyectos, tareasUI } from '../../src/lib/estado';
  import { usarNavegacion } from '../../src/lib/estado/navegacion.svelte';
  import Principal from '../../src/lib/shell/Principal.svelte';
  import { objetivosEjemplo, proyectosEjemplo, tema } from './hoyFixture';

  iniciarAccesibilidad();
  document.documentElement.dataset.theme = tema;
  authFde.usuario = { id: 'u', correo: 'prueba@quimera.local', nombre: 'Osarii', github: 'osarii', nombreGithub: 'Osarii', esFde: true } as typeof authFde.usuario;
  proyectos.lista = proyectosEjemplo;
  proyectos.cargado = true;
  tareasUI.objetivos = objetivosEjemplo;
  tareasUI.cargado = true;
  for (const [i, p] of proyectosEjemplo.entries()) {
    chats.porProyecto[p.id] = { proyectoId: p.id, creadoEn: '', actualizadoEn: '', mensajes: [{ id: `m${i}`, rol: 'asistente', texto: '', creadoEn: '', objetivoId: objetivosEjemplo[i].id }] };
  }
  usarNavegacion().irSeccion('hoy');
</script>

<div class="app-shell"><Principal /></div>

<style>
  .app-shell { display:flex; height:100dvh; overflow:hidden; }
</style>
