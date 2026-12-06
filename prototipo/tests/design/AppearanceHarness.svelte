<script lang="ts">
  // Test-only composition: production Svelte views with isolated in-memory data.
  // No authentication bypass is imported by the application build.
  import '../../src/app.css';
  import { iniciarAccesibilidad } from '../../src/lib/estado/accesibilidad.svelte';
  iniciarAccesibilidad();
  import { onMount } from 'svelte';
  import Principal from '../../src/lib/shell/Principal.svelte';
  import Paleta from '../../src/lib/shell/Paleta.svelte';
  import { authFde } from '../../src/lib/estado/authEscritorio.svelte';
  import Login from '../../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte';
  import EscuchaPublico from '../../src/lib/modulos/escucha-publico/EscuchaPublico.svelte';
  import { proyectos, tareasUI, chats, reuniones, tema, cambiarTema } from '../../src/lib/estado';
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
  proyectos.lista = [project, { ...project, id: 'visual-secondary', nombre: 'Proyecto de documentación', repo: '' }];
  proyectos.cargado = true;
  tareasUI.cargado = true;
  authFde.usuario = { id: 'visual-session', nombre: 'Usuario de Quimera', correo: '', esFde: true };
  tareasUI.objetivos = entries.map(entry => ({
    ...entry, politica: { modo: 'supervisado', intentos_por_agente: 1, intentos_totales: 1, sustituciones: 0, estancamiento: 1 },
    tareas: [{ id: 'fase-1', criterio: entry.titulo,
      estado: entry.estado === 'en_curso' ? 'en_curso' : entry.estado === 'verificado' ? 'verificada' : 'pendiente',
      intentos: 0, intentos_agente: 0, intentos_totales: 0, depende_de: [], revision_manual: false,
      archivos_aceptacion: [], agentes: [], motivo: '' }],
    avisos: [], creado_en: '2026-11-26T12:00:00Z', pausado: entry.estado === 'pausado',
    cancelado: false, vencido: false, invocaciones_reservadas: 0, revision_plan: 1,
  }));
  chats.porProyecto[project.id] = {
    proyectoId: project.id, creadoEn: '2026-11-26T12:00:00Z', actualizadoEn: '2026-11-26T12:00:00Z',
    mensajes: entries.map(entry => ({ id: `message-${entry.id}`, rol: 'asistente', texto: `Podemos revisar: ${entry.titulo.toLowerCase()}.`, creadoEn: '2026-11-26T12:00:00Z', objetivoId: entry.id })),
  };
  reuniones.cargado = true;
  onMount(() => { document.documentElement.dataset.theme = tema.actual; });
</script>

{#if screen === 'login' || screen === 'portal'}
  <main class="entry-screen">
    <button class="b theme-entry" aria-label="Cambiar tema de entrada" onclick={(e) => cambiarTema(e.currentTarget)}>Cambiar tema</button>
    {#if screen === 'login'}<section class="entry-card"><Login /></section>{:else}<EscuchaPublico />{/if}
  </main>
{:else}
  <div class="prueba-app"><Principal /><Paleta /></div>
{/if}

<style>
  .entry-screen { height:100dvh; overflow:auto; display:grid; place-items:center; padding:64px 20px; background:var(--bg); }
  .entry-card { width:min(400px,100%); padding:32px; border:1px solid var(--linea); border-radius:16px; background:var(--panel); }
  .theme-entry { position:fixed; right:16px; top:16px; }
  .prueba-app { height:100dvh; display:flex; overflow:hidden; }
  @media(max-width:720px) { .entry-card { padding:24px; } }
</style>
