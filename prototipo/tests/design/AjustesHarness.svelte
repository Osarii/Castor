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
  import { proyectos, tareasUI } from '../../src/lib/estado';
  import { usarNavegacion } from '../../src/lib/estado/navegacion.svelte';
  import type { Seccion } from '../../src/lib/estado/navegacion.svelte';
  import Principal from '../../src/lib/shell/Principal.svelte';
  import AjustesIntegrados from '../../src/lib/shell/AjustesIntegrados.svelte';

  import { prepararTelefono } from './telefonoFixture';
  import { servicioCuotas } from '../../src/lib/modulos/cuotas/servicio';

  // Datos ficticios. ?seccion=cuotas&tema=light&caso=pendiente
  const q = new URLSearchParams(location.search), caso = q.get('caso');
  iniciarAccesibilidad();
  document.documentElement.dataset.theme = q.get('tema') ?? 'dark';
  authFde.usuario = caso === 'sin-sesion' ? null : {
    id: 'u', correo: 'jared@ejemplo.com', nombre: 'Jared', github: 'Osarii', correoConfirmado: true, esFde: true,
    correoPendiente: caso === 'pendiente' ? 'nuevo.correo.bastante.largo@ejemplo-de-empresa.com' : '',
  };
  if (caso === 'error') authFde.errorCorreo = 'Ese correo pertenece a otra cuenta. Usa otro correo o consulta con la administración.';
  if (!['sin-leer', 'vacio', 'error'].includes(caso ?? '')) void servicioCuotas.listar().then(l => l.forEach(c => void servicioCuotas.consultar(c.proveedor, c.id)));
  prepararTelefono(caso ?? 'normal');
  proyectos.cargado = true;
  tareasUI.cargado = true;
  usarNavegacion().irSeccion((q.get('seccion') ?? 'ajustes') as Seccion);
</script>

<div class="app-shell">{#if q.has('solo')}<AjustesIntegrados />{:else}<Principal />{/if}</div>

<style>
  .app-shell { display:flex; height:100dvh; overflow:hidden; }
  .app-shell > :global(.ajustes) { flex:1; }
</style>
