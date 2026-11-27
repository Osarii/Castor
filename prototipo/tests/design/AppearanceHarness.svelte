<script lang="ts">
  // Test-only composition: production Svelte views with isolated in-memory data.
  // No authentication bypass is imported by the application build.
  import '../../src/app.css';
  import { iniciarAccesibilidad } from '../../src/lib/estado/accesibilidad.svelte';
  iniciarAccesibilidad();
  import { onMount } from 'svelte';
  import Ventana from '../../src/lib/shell/Ventana.svelte';
  import Paleta from '../../src/lib/shell/Paleta.svelte';
  import BarraTitulo from '../../src/lib/shell/BarraTitulo.svelte';
  import BarraEstado from '../../src/lib/shell/BarraEstado.svelte';
  import Riel from '../../src/lib/shell/Riel.svelte';
  import Arbol from '../../src/lib/shell/Arbol.svelte';
  import Lista from '../../src/lib/modulos/proyecto/Lista.svelte';
  import Proyecto from '../../src/lib/modulos/proyecto/Proyecto.svelte';
  import Reuniones from '../../src/lib/modulos/reuniones/Reuniones.svelte';
  import Quimera from '../../src/lib/modulos/quimera/Quimera.svelte';
  import Ajustes from '../../src/lib/modulos/ajustes/Ajustes.svelte';
  import Escucha from '../../src/lib/modulos/escucha/Escucha.svelte';
  import Login from '../../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte';
  import EscuchaPublico from '../../src/lib/modulos/escucha-publico/EscuchaPublico.svelte';
  import { nav, proyectos, tareasUI, chats, reuniones, tema, cambiarTema } from '../../src/lib/estado';
  import type { Proyecto as Project } from '../../src/lib/tipos';
  import type { ObjetivoPersistente } from '../../src/lib/servicios/objetivos';
  const screen = new URLSearchParams(location.search).get('screen');
  const project: Project = {
    id: 'visual-project', nombre: 'Portal de clientes', iniciales: 'PC', color: 'var(--pri)',
    estado: 'curso', estadoTexto: 'En curso', subtitulo: 'Proyecto de prueba', x: 0, y: 0,
    resumen: { texto: 'Prueba de presentación', pasos: 0, filas: [] }, etapas: [], tareas: [],
    dispositivo: 'Equipo de prueba', repo: '/proyecto-de-prueba', base_commit: 'main',
  };
  const entries: { id: string; titulo: string; estado: ObjetivoPersistente['estado'] }[] = [
    { id: 'review', titulo: 'Validar la nueva portada', estado: 'esperando_operador' },
    { id: 'active', titulo: 'Preparar el área de clientes', estado: 'en_curso' },
    { id: 'done', titulo: 'Revisar la navegación', estado: 'verificado' },
    { id: 'paused', titulo: 'Organizar la documentación', estado: 'pausado' },
  ];
  proyectos.lista = [project]; proyectos.cargado = true;
  tareasUI.objetivos = entries.map(entry => ({
    ...entry, politica: { modo: 'supervisado', intentos_por_agente: 1, intentos_totales: 1, sustituciones: 0, estancamiento: 1 },
    tareas: [], avisos: [], creado_en: '2026-11-26T12:00:00Z', pausado: entry.estado === 'pausado',
    cancelado: false, vencido: false, invocaciones_reservadas: 0, revision_plan: 1,
  }));
  chats.porProyecto[project.id] = {
    proyectoId: project.id, creadoEn: '2026-11-26T12:00:00Z', actualizadoEn: '2026-11-26T12:00:00Z',
    mensajes: entries.map(entry => ({ id: `message-${entry.id}`, rol: 'asistente', texto: `Podemos revisar: ${entry.titulo.toLowerCase()}.`, creadoEn: '2026-11-26T12:00:00Z', objetivoId: entry.id })),
  };
  reuniones.cargado = true;
  nav.arbolVisible = false;
  onMount(() => { document.documentElement.dataset.theme = tema.actual; });
</script>

{#if screen === 'login' || screen === 'portal'}
  <main class="entry-screen">
    <button class="b theme-entry" aria-label="Cambiar tema de entrada" onclick={(e) => cambiarTema(e.currentTarget)}>Cambiar tema</button>
    {#if screen === 'login'}<section class="entry-card"><Login /></section>{:else}<EscuchaPublico />{/if}
  </main>
{:else}
  <Ventana arbolVisible={nav.arbolVisible || nav.menuMovil} derechoVisible={false}>
    {#snippet titulo()}<BarraTitulo />{/snippet}
    {#snippet riel()}<Riel />{/snippet}
    {#snippet arbol()}<Arbol />{/snippet}
    {#snippet derecho()}{/snippet}
    {#snippet estado()}<BarraEstado />{/snippet}
    <main class="app-main" id="contenido"><div class="app-content">
      {#if nav.proyecto}<Proyecto />
      {:else if nav.seccion === 'entradas'}{#if nav.entrada === 'reportes'}<Escucha />{:else}<Reuniones />{/if}
      {:else if nav.seccion === 'biblioteca'}<Quimera />
      {:else if nav.seccion === 'ajustes'}<Ajustes />
      {:else}<Lista />{/if}
    </div></main>
  </Ventana>
  <Paleta />
{/if}

<style>
  .app-main { min-width:0; min-height:0; overflow:hidden; background:var(--centro); }
  .app-content { height:100%; overflow:auto; padding:18px 24px 24px; }
  .entry-screen { height:100dvh; overflow:auto; display:grid; place-items:center; padding:64px 20px; background:var(--bg); }
  .entry-card { width:min(400px,100%); padding:32px; border:1px solid var(--linea); border-radius:16px; background:var(--panel); }
  .theme-entry { position:fixed; right:16px; top:16px; }
  @media(max-width:720px) { .app-content { padding:14px; } .entry-card { padding:24px; } }
</style>
