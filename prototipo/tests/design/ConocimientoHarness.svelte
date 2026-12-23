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
  import type { CasoMemoria } from '../../src/lib/servicios/objetivos';
  import type { Memoria, Nota } from '../../src/lib/modulos/cerebro/modelo';
  import type { Pregunta } from '../../src/lib/modulos/cerebro/preguntas';
  import type { Proyecto } from '../../src/lib/tipos';

  const consulta = new URLSearchParams(location.search);
  const estado = consulta.get('estado') ?? 'memorias';
  const vista = consulta.get('vista');
  const seccion = vista === 'preguntas' || vista === 'biblioteca' ? vista
    : estado === 'preguntas' ? 'preguntas'
    : ['casos', 'caso-detalle'].includes(estado) ? 'biblioteca' : 'cerebro';
  const esError = estado === 'error';
  const esVacio = estado === 'vacio';
  const commitEjemplo = 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa';

  const listaProyectos: Proyecto[] = [
    {
      id: 'vigilia', nombre: 'Vigilia de libros', iniciales: 'V', color: 'var(--txt)', estado: 'curso',
      estadoTexto: '', subtitulo: '', x: 0, y: 0, resumen: { texto: '', pasos: 0, filas: [] },
      etapas: [], tareas: [], dispositivo: '', repo: '/ejemplos/vigilia', trabajo_id: 'trab-vigilia',
      base_commit: commitEjemplo,
    },
    {
      id: 'agenda', nombre: 'Agenda de partidos', iniciales: 'A', color: 'var(--txt)', estado: 'ok',
      estadoTexto: '', subtitulo: '', x: 0, y: 0, resumen: { texto: '', pasos: 0, filas: [] },
      etapas: [], tareas: [], dispositivo: '', repo: '/ejemplos/agenda', trabajo_id: 'trab-agenda',
    },
  ];

  let notasEjemplo: Nota[] = esVacio ? [] : [
    {
      id: 'nota-1',
      tipo: 'decision',
      texto: 'Las fechas de vencimiento se guardan siempre en UTC y se muestran en hora de Costa Rica.',
      tarea: 'fase-datos',
      archivos: ['src/lib/fechas.ts', 'src/lib/calendario.svelte'],
    },
    {
      id: 'nota-2',
      tipo: 'comentario',
      texto: 'No mostrar identificadores internos en la lista de reuniones ni en las filas de reportes.',
      tarea: 'fase-ui',
      archivos: ['src/lib/modulos/reuniones/Reuniones.svelte'],
    },
    {
      id: 'nota-3',
      tipo: 'leccion',
      texto: 'Al cambiar de proyecto en el inspector hay que invalidar cualquier lectura pendiente para no mostrar contenido viejo.',
      tarea: 'fase-inspector',
      archivos: ['src/lib/modulos/inspector/Inspector.svelte'],
      caduca: Math.floor(Date.now() / 1000) + 30 * 86400,
    },
  ];

  let preguntasEjemplo: Pregunta[] = esVacio ? [] : [
    {
      objetivo: 'trab-vigilia',
      mision: 'mis-confirmacion-borrado',
      titulo: '¿Confirmar borrado de notas en dos pasos?',
      pregunta: 'Cuando alguien toca «Borrar nota», preferís que pida confirmación en la misma fila antes de eliminarla o que se borre al toque con opción de deshacer?',
      tarea: 'Ajustes de memoria',
    },
    {
      objetivo: 'trab-vigilia',
      mision: 'mis-orden-reuniones',
      titulo: '¿Mostrar primero las reuniones sin proyecto?',
      pregunta: 'En la lista de transcripciones, ordenamos solo por fecha más reciente o ponemos arriba las que todavía no tienen proyecto vinculado?',
      tarea: 'Lista de transcripciones',
    },
  ];

  const casosEjemplo: CasoMemoria[] = esVacio ? [] : [
    {
      mision: 'caso-1',
      objetivo: 'Evitar que el selector de proyecto se corte en ventanas de 1100 px',
      criterio: 'En 1100×700 el nombre completo del proyecto se lee sin solaparse con el botón de actualizar.',
      tarea: 'Diseño responsivo',
    },
    {
      mision: 'caso-2',
      objetivo: 'Mantener el foco del teclado al cerrar la hoja de confirmación',
      criterio: 'Al presionar Escape o Volver, el foco regresa al botón que abrió la confirmación.',
      tarea: 'Accesibilidad',
    },
  ];

  iniciarAccesibilidad();
  authFde.usuario = { id: 'ensayo', correo: 'prueba@quimera.local', nombre: 'Osarii', github: 'osarii', nombreGithub: 'Osarii', esFde: true } as typeof authFde.usuario;
  proyectos.lista = listaProyectos;
  proyectos.cargado = true;
  chats.contextos = { vigilia: { repo: '/ejemplos/vigilia', base_commit: commitEjemplo, archivos_codigo: [], archivos_pruebas: [] } };
  tareasUI.objetivos = [];
  tareasUI.cargado = true;

  let memoriaActiva = true;
  function memoria(): Memoria {
    return { version: 1, activo: memoriaActiva, notas: notasEjemplo };
  }

  Object.assign(window, {
    async responderEnsayoConocimiento(comando: string, args?: {
      accion?: string;
      datos?: { activo?: boolean; id?: string; mision?: string };
      consulta?: string;
    }) {
      const accion = args?.accion;
      const datos = args?.datos;
      if (comando === 'cerebro') {
        if (estado === 'carga') await new Promise(resolve => setTimeout(resolve, 8500));
        if (esError) throw new Error(accion === 'preguntas' ? 'No se pudieron leer las preguntas.' : 'No se pudo leer la memoria.');
        if (accion === 'activar') memoriaActiva = datos?.activo ?? memoriaActiva;
        if (accion === 'borrar') notasEjemplo = notasEjemplo.filter(nota => nota.id !== datos?.id);
        if (accion === 'responder' || accion === 'cancelar_pregunta') {
          preguntasEjemplo = preguntasEjemplo.filter(pregunta => pregunta.mision !== datos?.mision);
          return null;
        }
        if (accion === 'preguntas') return preguntasEjemplo;
        if (accion === 'listar' || accion === 'activar' || accion === 'borrar') return memoria();
      }
      if (comando === 'objetivos' && accion === 'memoria') {
        if (esError) throw new Error('El historial del proyecto no respondió.');
        return casosEjemplo;
      }
      if (comando === 'listar_proyectos') return { proyectos: listaProyectos.map(p => ({ ...p, estado_texto: p.estadoTexto })) };
      if (comando === 'objetivos' && accion === 'listar') return [];
      if (comando === 'objetivos' && accion === 'listar_si_cambio') return { version: '1', objetivos: [] };
      if (comando === 'buscar_casos') {
        const q = args?.consulta?.toLocaleLowerCase('es-CR') ?? '';
        return { casos: casosEjemplo.filter(caso => caso.objetivo.toLocaleLowerCase('es-CR').includes(q))
          .map(caso => ({ fingerprint: caso.mision, mensaje: caso.objetivo, tool: caso.tarea, error_class: 'Caso verificado', similitud: .94 })) };
      }
      if (comando === 'git_head') return commitEjemplo;
      if (comando === 'agentes_registro') return [];
      if (['api_keys_listar', 'cuentas_agente_listar'].includes(comando)) return [];
      return null;
    },
  });

  usarNavegacion().irSeccion(seccion);

  function mostrarCaso(nodo: HTMLElement) {
    if (estado !== 'caso-detalle' && !(estado === 'vacio' && seccion === 'biblioteca')) return;
    const observador = new MutationObserver(() => {
      const cantidad = estado === 'vacio' ? 0 : casosEjemplo.length;
      const boton = [...nodo.querySelectorAll<HTMLButtonElement>('[aria-label="Colecciones"] button')]
        .find(b => b.textContent?.includes(`Casos verificados (${cantidad})`));
      if (!boton) return;
      observador.disconnect();
      boton.click();
    });
    observador.observe(nodo, { childList: true, subtree: true, characterData: true });
    return { destroy: () => observador.disconnect() };
  }
</script>

<div class="app-shell" use:mostrarCaso><Principal /></div>

<style>
  .app-shell { display: flex; height: 100dvh; overflow: hidden; }
</style>
