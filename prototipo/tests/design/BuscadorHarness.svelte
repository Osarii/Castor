<script lang="ts">
  import '@fontsource/barlow-condensed/600.css';
  import '@fontsource/barlow-condensed/700.css';
  import '@fontsource/dm-sans/400.css';
  import '@fontsource/dm-sans/500.css';
  import '@fontsource/dm-sans/600.css';
  import '@fontsource/dm-sans/700.css';
  import '../../src/app.css';
  import { onMount, tick } from 'svelte';
  import { chats, proyectos, tareasUI, usarNavegacion } from '../../src/lib/estado';
  import { iniciarAccesibilidad } from '../../src/lib/estado/accesibilidad.svelte';
  import { authFde } from '../../src/lib/estado/authEscritorio.svelte';
  import type { EstadoTarea, ObjetivoPersistente } from '../../src/lib/modulos/persistente/contrato';
  import Principal from '../../src/lib/shell/Principal.svelte';
  import type { Proyecto } from '../../src/lib/tipos';

  const estado = new URLSearchParams(location.search).get('estado') ?? 'vacio';
  const consultas: Record<string, string> = { resultados: 'notas', proyecto: 'atlas', nada: 'cafetera lunar', buscando: 'diagramas' };
  const ahora = Date.now();
  const fecha = (i: number) => new Date(ahora - i * 3_600_000).toISOString();
  const casos: { id: string; nombre: string; tarea: string; fases: EstadoTarea[] }[] = [
    { id: 'atlas', nombre: 'Atlas de senderos', tarea: 'Preparar el mapa sin conexión', fases: ['verificada', 'esperando_aprobacion', 'pendiente'] },
    { id: 'cuaderno', nombre: 'Cuaderno de campo', tarea: 'Ordenar notas de campo', fases: ['verificada', 'en_curso', 'pendiente', 'pendiente'] },
    { id: 'notas', nombre: 'Notas de la costa', tarea: 'Agregar notas a las caminatas', fases: ['verificada', 'verificada', 'verificada', 'verificada', 'verificada'] },
  ];
  const titulosFase = ['Datos del recorrido', 'Mapa de la ruta', 'Pruebas', 'Ajustes', 'Publicación'];
  const objetivos: ObjetivoPersistente[] = casos.map(({ id, tarea, fases }, i) => ({
    id: `plan-${id}`, titulo: tarea, creado_en: fecha(i), pausado: false, cancelado: false, vencido: false,
    estado: fases.includes('esperando_aprobacion') ? 'esperando_operador' : fases.includes('en_curso') ? 'en_curso' : 'verificado',
    politica: { modo: 'supervisado', intentos_por_agente: 2, intentos_totales: 3, sustituciones: 1, estancamiento: 2 },
    invocaciones_reservadas: 1, revision_plan: 1, avisos: [],
    tareas: fases.map((estado, f) => ({
      id: `fase-${f + 1}`, estado, criterio: titulosFase[f], intentos: 1, intentos_agente: 1, intentos_totales: 1,
      depende_de: [], revision_manual: false, archivos_aceptacion: [], agentes: ['codex'], motivo: '',
      plan_fase: { id: `fase-${f + 1}`, titulo: titulosFase[f], area: 'frontend', detalle: '', archivos: [], pasos: [] },
    })),
  }));

  iniciarAccesibilidad();
  const cuenta = 'ensayo-buscador';
  authFde.usuario = { id: cuenta, correo: 'prueba@quimera.local', nombre: 'Jared', github: 'jared', nombreGithub: 'Jared', esFde: true } as typeof authFde.usuario;
  proyectos.lista = casos.map(({ id, nombre }, i): Proyecto => ({
    id, nombre, iniciales: nombre[0], color: 'var(--txt)', estado: i === 2 ? 'ok' : 'curso', estadoTexto: '',
    x: 0, y: 0, subtitulo: '', resumen: { texto: '', pasos: 0, filas: [] }, etapas: [], tareas: [], dispositivo: '',
  }));
  proyectos.cargado = true;
  tareasUI.objetivos = objetivos;
  tareasUI.cargado = true;
  tareasUI.abiertas = ['plan-atlas', 'plan-cuaderno'];
  localStorage.setItem(`quimera:buscador-recientes:${cuenta}`, JSON.stringify(['t-plan-cuaderno', 'p-cuaderno', 'p-notas']));
  localStorage.setItem(`quimera-bot-historial-v1:${cuenta}`, JSON.stringify([{
    id: 'conversacion-notas', titulo: 'Ideas para las notas del recorrido',
    mensajes: [{ id: 'm1', rol: 'usuario', fecha: ahora, texto: '¿Cómo ordeno las notas del recorrido?' }],
  }]));
  for (const [i, { id }] of casos.entries()) {
    chats.porProyecto[id] = {
      proyectoId: id, creadoEn: fecha(i), actualizadoEn: fecha(i),
      mensajes: [{ id: `mensaje-${id}`, rol: 'asistente', texto: '', creadoEn: fecha(i), objetivoId: objetivos[i].id }],
    };
  }
  usarNavegacion().irSeccion('bot-quimera');

  Object.assign(window, {
    responderEnsayoBuscador(comando: string, args?: { accion?: string; datos?: { texto?: string } }) {
      if (comando === 'objetivos' && args?.accion === 'listar') return objetivos;
      if (comando === 'objetivos' && args?.accion === 'listar_si_cambio') return { version: '1', objetivos };
      if (comando === 'agentes_registro') return [{
        id: 'codex', nombre: 'Codex', instalado: true, estado_sesion: 'sesion_activa',
        lee: true, escribe: true, sandbox: true, recibos: true, planifica: true, api: false,
      }];
      if (comando === 'biblioteca' && args?.accion === 'buscar') {
        const texto = args.datos?.texto;
        const items = texto === 'diagramas' ? [{ id: 'skill-diagramas', name: 'Diagramas de proyecto' }] : [];
        const respuesta = {
          version: 1, fuente: 'Ensayo', actualizadoEn: ahora, desdeCache: false, aviso: '', totalCatalogo: 1,
          totalFiltrados: items.length, pagina: 1, totalPaginas: 1, limite: 12, conteos: {}, categorias: [], items,
        };
        if (estado === 'buscando' && texto === 'diagramas') {
          return new Promise(resolve => {
            window.addEventListener('buscador:resolver-skills', () => resolve(respuesta), { once: true });
          });
        }
        return respuesta;
      }
      return null;
    },
  });

  onMount(() => {
    const disparador = document.querySelector<HTMLButtonElement>('button[data-recorrido="buscar"]');
    disparador?.focus();
    disparador?.click();
    void tick().then(() => {
      const campo = document.querySelector<HTMLInputElement>('[role="dialog"] input[role="combobox"]');
      if (!campo) return;
      campo.value = consultas[estado] ?? '';
      campo.dispatchEvent(new Event('input', { bubbles: true }));
    });
  });
</script>

<div class="app-shell"><Principal /></div>

<style>
  .app-shell { display:flex; height:100dvh; overflow:hidden; }
</style>
