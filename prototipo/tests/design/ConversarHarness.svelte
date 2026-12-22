<script lang="ts">
  import '@fontsource/barlow-condensed/600.css';
  import '@fontsource/barlow-condensed/700.css';
  import '@fontsource/dm-sans/400.css';
  import '@fontsource/dm-sans/500.css';
  import '@fontsource/dm-sans/600.css';
  import '@fontsource/dm-sans/700.css';
  import '../../src/app.css';
  import { onMount, tick } from 'svelte';
  import { iniciarAccesibilidad } from '../../src/lib/estado/accesibilidad.svelte';
  import { chats, proyectos, tareasUI, usarNavegacion } from '../../src/lib/estado';
  import { interfaz } from '../../src/lib/shell/escritorio.svelte';
  import Principal from '../../src/lib/shell/Principal.svelte';
  import { authFde } from '../../src/lib/estado/authEscritorio.svelte';
  import type { ConversacionBot } from '../../src/lib/modulos/asistente/conversacionModelo';

  const parametros = new URLSearchParams(location.search);
  const tema = parametros.get('tema') === 'light' ? 'light' : 'dark';
  const estado = parametros.get('estado') ?? 'portada';
  const historialId = `ensayo-conversar-${estado}`;
  const claveHistorial = `quimera-bot-historial-v1:${historialId}`;

  // El panel solo comprueba la sesión con la ventana al frente.
  document.hasFocus = () => true;
  iniciarAccesibilidad();
  authFde.usuario = { id: historialId, correo: 'prueba@quimera.local', nombre: 'Osarii', github: 'osarii', nombreGithub: 'Osarii', esFde: true } as typeof authFde.usuario;
  document.documentElement.dataset.theme = tema;

  const ahora = Date.now();
  const min = 60_000;
  const hora = 60 * min;
  const dia = 24 * hora;

  const proyectosEjemplo = [
    { id: 'p-quimera', nombre: 'Quimera', ruta: '/tmp/quimera', icono: '📦', ramaBase: 'main', iniciales: 'P', color: 'var(--pri)', estado: 'curso', estadoTexto: 'En curso', subtitulo: '', resumen: { texto: '', pasos: 0, filas: [] }, etapas: [], tareas: [], dispositivo: '', repo: '', base_commit: '' },
    { id: 'p-castor', nombre: 'Castor Web', ruta: '/tmp/castor', icono: '🧩', ramaBase: 'main', iniciales: 'P', color: 'var(--pri)', estado: 'curso', estadoTexto: 'En curso', subtitulo: '', resumen: { texto: '', pasos: 0, filas: [] }, etapas: [], tareas: [], dispositivo: '', repo: '', base_commit: '' },
    { id: 'p-notas', nombre: 'Notas de Campo', ruta: '/tmp/notas', icono: '📝', ramaBase: 'main', iniciales: 'P', color: 'var(--pri)', estado: 'curso', estadoTexto: 'En curso', subtitulo: '', resumen: { texto: '', pasos: 0, filas: [] }, etapas: [], tareas: [], dispositivo: '', repo: '', base_commit: '' },
  ] as unknown as typeof proyectos.lista;

  const fases = [['p-quimera', 'Quimera', ['verificada', 'verificada', 'en_curso', 'pendiente']],
    ['p-castor', 'Castor Web', ['verificada', 'fallida', 'pendiente']], ['p-notas', 'Notas de Campo', ['verificada', 'verificada']]] as const;
  const objetivosEjemplo = fases.map(([proyecto, titulo, estados], i) => ({
    id: `o-${proyecto}`, titulo, estado: estados.every(e => e === 'verificada') ? 'verificado' : 'en_curso',
    politica: { modo: 'supervisado', intentos_por_agente: 2, intentos_totales: 3, sustituciones: 1, estancamiento: 2 },
    creado_en: new Date(ahora - (i + 1) * dia).toISOString(), pausado: false, cancelado: false, vencido: false,
    invocaciones_reservadas: 1, revision_plan: 1, avisos: [],
    tareas: estados.map((e, f) => ({
      id: `fase-${f + 1}`, criterio: `Fase ${f + 1}`, estado: e, intentos: 1, intentos_agente: 1, intentos_totales: 1, depende_de: [],
      revision_manual: false, archivos_aceptacion: [], agentes: ['agy'], motivo: '', mision: `m${i}-${f}`,
    })),
  })) as unknown as typeof tareasUI.objetivos;

  proyectos.lista = proyectosEjemplo;
  proyectos.cargado = true;
  tareasUI.objetivos = objetivosEjemplo;
  tareasUI.cargado = true;
  for (const [i, p] of proyectosEjemplo.entries()) {
    chats.porProyecto[p.id] = { proyectoId: p.id, creadoEn: '', actualizadoEn: '', mensajes: [{ id: `m${i}`, rol: 'asistente', texto: '', creadoEn: '', objetivoId: objetivosEjemplo[i].id }] };
  }
  usarNavegacion().irSeccion('bot-quimera');

  const conversacionesEjemplo: ConversacionBot[] = [
    {
      id: 'c-hoy-1',
      proyecto: 'p-quimera',
      titulo: 'Resumen del estado de Quimera',
      mensajes: [
        { id: 'm1', rol: 'usuario', fecha: ahora - 35 * min, texto: '¿Cómo va Quimera hoy y qué conviene revisar primero?' },
        {
          id: 'm2',
          rol: 'asistente',
          fecha: ahora - 34 * min,
          texto: `## Estado actual de Quimera

Hay **una tarea en curso** y una verificada. Conviene atender primero lo que te necesita en Castor Web.

### Qué revisar primero
- **Castor Web:** *Ajustar contraste del tema claro* está esperando tu decisión.
- **Quimera:** *Rediseñar portada de Conversar* sigue avanzando.

\`\`\`ts
// Verificación rápida antes de cerrar la ronda
bun test src/lib
bunx --bun svelte-check --tsconfig ./tsconfig.json
\`\`\`

Podés abrir el proyecto desde la lista o pedirme que prepare un borrador de tarea.`,
        },
        { id: 'm3', rol: 'usuario', fecha: ahora - 20 * min, texto: '¿Qué pruebas cubren la animación de voz?' },
        {
          id: 'm4',
          rol: 'asistente',
          fecha: ahora - 19 * min,
          texto: 'Las pruebas de la caja de dictado viven en `cajaDictadoModelo.test.ts` y `dictadoModelo.test.ts`. No tocamos ningún archivo de `src/lib/ui/voz`.',
        },
      ],
    },
    {
      id: 'c-ayer-1',
      proyecto: 'p-castor',
      titulo: 'Contraste en tema claro',
      mensajes: [
        { id: 'a1', rol: 'usuario', fecha: ahora - 26 * hora, texto: 'Revisá los colores del tema claro en Castor Web.' },
        { id: 'a2', rol: 'asistente', fecha: ahora - 25 * hora, texto: 'Los textos secundarios usan `--txt2` sobre `--hoy-fondo` (`#e5e1e6`). El contraste pasa bien en títulos y filas.' },
      ],
    },
    {
      id: 'c-antes-1',
      proyecto: 'p-notas',
      titulo: 'Ideas para el resumen semanal',
      mensajes: [
        { id: 'n1', rol: 'usuario', fecha: ahora - 4 * dia, texto: 'Sugerime una estructura corta para el resumen semanal.' },
        { id: 'n2', rol: 'asistente', fecha: ahora - 4 * dia, texto: '1. Qué se terminó esta semana\n2. Qué sigue en curso\n3. Qué necesita tu decisión' },
      ],
    },
  ];

  if (estado === 'vacio') {
    localStorage.setItem(claveHistorial, '[]');
  } else {
    localStorage.setItem(claveHistorial, JSON.stringify(conversacionesEjemplo));
  }

  if (estado === 'portada') {
    interfaz.conversacion = 'nueva';
  }

  // Mock de Tauri para que el harness muestre los componentes reales sin backend.
  const win = window as unknown as {
    __TAURI_INTERNALS__?: {
      invoke: (cmd: string, args?: unknown) => Promise<unknown>;
      transformCallback?: (cb: (data: unknown) => void) => number;
    };
    __TAURI_EVENT_PLUGIN_INTERNALS__?: Record<string, unknown>;
  };

  let cbSeq = 1;
  win.__TAURI_INTERNALS__ = {
    transformCallback: () => cbSeq++,
    invoke: async (cmd: string) => {
      if (cmd === 'asistente_proveedores') {
        return { proveedores: ['claude', 'codex'], version: '2.1.14', cuenta: 'personal' };
      }
      if (cmd === 'asistente_cancelar') return null;
      if (cmd === 'asistente_consultar') {
        if (estado === 'pensando') {
          return new Promise(() => {});
        }
        if (estado === 'error') {
          throw 'No se pudo completar la consulta porque se agotó el tiempo de espera. Volvé a intentarlo.';
        }
        if (estado === 'propuesta') {
          return {
            texto: 'Preparé dos acciones para abrir el proyecto y buscar las tareas relacionadas.',
            acciones: [
              { tipo: 'proyecto', proyecto: 0 },
              { tipo: 'buscar', texto: 'contraste' },
            ],
          };
        }
        return { texto: 'Todo en orden. ¿Querés que revise algún otro proyecto?', acciones: [] };
      }
      if (cmd === 'plugin:event|listen') return 1;
      if (cmd === 'plugin:event|unlisten') return null;
      return null;
    },
  };
  win.__TAURI_EVENT_PLUGIN_INTERNALS__ = {};

  onMount(async () => {
    if (estado === 'pensando' || estado === 'error' || estado === 'propuesta') {
      await tick();
      await new Promise(r => setTimeout(r, 120));
      const textarea = document.querySelector<HTMLTextAreaElement>('textarea[aria-label="Mensaje para Quimera"]');
      if (textarea) {
        textarea.value = estado === 'propuesta'
          ? 'Abrí Quimera y buscá las tareas de contraste'
          : estado === 'error'
            ? 'Resume el último cierre'
            : 'Revisá el avance de todos mis proyectos';
        textarea.dispatchEvent(new Event('input', { bubbles: true }));
        await tick();
        const form = document.querySelector<HTMLFormElement>('form[aria-label="Enviar mensaje"]');
        form?.dispatchEvent(new SubmitEvent('submit', { bubbles: true, cancelable: true }));
      }
    }
  });
</script>

<div class="marco-ensayo">
  <Principal />
</div>

<style>
  .marco-ensayo {
    display: flex;
    height: 100dvh;
    overflow: hidden;
    background: var(--hoy-fondo);
  }
</style>
