<script lang="ts">
  import '../../src/app.css';
  import { iniciarAccesibilidad } from '../../src/lib/estado/accesibilidad.svelte';
  import { proyectos, tareasUI, chats } from '../../src/lib/estado';
  import { usarNavegacion } from '../../src/lib/estado/navegacion.svelte';
  import { objetivosEstres } from '../../src/lib/modulos/persistente/estresPintadoModelo';
  import TableroProyecto from '../../src/lib/modulos/proyecto/TableroProyecto.svelte';
  import FasesResumen from '../../src/lib/modulos/persistente/FasesResumen.svelte';
  import type { Proyecto } from '../../src/lib/tipos';
  import { mockIPC } from '@tauri-apps/api/mocks';
  iniciarAccesibilidad();
  const { nav, irProyecto } = usarNavegacion();
  const proyecto: Proyecto = {
    id: 'portada', nombre: 'Tickets', iniciales: 'TK', color: 'var(--pri)', estado: 'curso', estadoTexto: 'En curso',
    subtitulo: '', x: 0, y: 0, resumen: { texto: '', pasos: 0, filas: [] }, etapas: [], tareas: [],
    dispositivo: '', repo: '', base_commit: '',
  };
  const objetivo = objetivosEstres(0)[0];
  objetivo.titulo = 'Preparar bandeja de tickets';
  objetivo.tareas = ['verificada', 'en_curso', 'bloqueada'].map((estado, i) => ({ ...objetivo.tareas[0],
    id: `fase-${i}`, estado: estado as 'verificada' | 'en_curso' | 'bloqueada', agentes: ['antigravity'],
    criterio: `${['Bandeja de tickets', 'Filtro por prioridad', 'Vista de detalle'][i]}: Mostrar el trabajo registrado y permitir revisarlo desde la aplicación.`,
    motivo: i === 2 ? 'ERROR_DESCONOCIDO: diagnóstico interno' : '',
    uso_intentos: [{ mision: `corrida-${i}`, agente: 'antigravity', reservadas: 1,
      uso_observado: { invocaciones_por_proveedor: {}, duracion_ms: 65000 } }], mision: `corrida-${i}`,
  }));
  proyectos.lista = [proyecto];
  tareasUI.objetivos = [objetivo];
  tareasUI.cargado = true;
  chats.porProyecto[proyecto.id] = { proyectoId: proyecto.id, creadoEn: '', actualizadoEn: '', mensajes: [
    { id: 'mensaje', rol: 'asistente', texto: '', creadoEn: '', objetivoId: objetivo.id },
  ] };
  irProyecto(proyecto.id, 'resumen');
  mockIPC((comando, args) => {
    if (comando === 'objetivos' && args?.accion === 'trabajando') return { trabajando: true };
    throw new Error('Sin evidencia en el ensayo');
  });
</script>

<main>
  {#if nav.tarea}
    <FasesResumen {objetivo} seguirNavegacion={true} />
  {:else}
    <TableroProyecto {proyecto} avances={new Map()} nuevaTarea={() => {}} />
  {/if}
</main>

<style>
  main { height:100vh; overflow:auto; background:var(--fondo); color:var(--txt); container:proyecto / inline-size; }
</style>
