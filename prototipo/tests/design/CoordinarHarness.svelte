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
  import { chats, proyectos, tareasUI, usarNavegacion } from '../../src/lib/estado';
  import Principal from '../../src/lib/shell/Principal.svelte';
  import type { ObjetivoPersistente, EstadoTarea } from '../../src/lib/modulos/persistente/contrato';
  import type { FasePrevista } from '../../src/lib/servicios/vistaFases';
  import type { Proyecto } from '../../src/lib/tipos';

  const consulta = new URLSearchParams(location.search);
  const estado = consulta.get('estado') ?? 'inicio';
  const necesitaFase = estado === 'detenido' && consulta.get('fase') === 'atencion';
  const nombres = [
    'Mapa de senderos', 'Biblioteca del barrio', 'Agenda de partidos', 'Inventario del taller',
    'Recetas de la semana', 'Archivo de fotografías', 'Cuentas de la casa', 'Bitácora de caminatas',
  ];
  const lista: Proyecto[] = estado === 'vacio' ? [] : nombres.map((nombre, i) => ({
    id: `proyecto-${i + 1}`, nombre, iniciales: nombre[0], color: 'var(--txt)', estado: 'ok',
    estadoTexto: '', subtitulo: '', x: 0, y: 0, resumen: { texto: '', pasos: 0, filas: [] },
    etapas: [], tareas: [], dispositivo: '', repo: `/ejemplos/coordinar/${i + 1}`,
  }));
  const pedido = 'Quiero que se puedan guardar senderos favoritos y encontrarlos sin conexión.';
  const base = 'ae14c2974d17d224635511867430fb594ddbe73e';
  const fecha = '2026-12-20T16:00:00Z';
  const fases: FasePrevista[] = [
    { id: 'guardar', titulo: 'Guardar senderos favoritos', area: 'datos', detalle: 'Guardar los favoritos en el dispositivo.', archivos: ['src/favoritos.ts'] },
    { id: 'consultar', titulo: 'Consultar favoritos sin conexión', area: 'frontend', detalle: 'Mostrar los senderos guardados aunque no haya internet.', archivos: ['src/Favoritos.svelte'], depende_de: ['guardar'] },
    { id: 'comprobar', titulo: 'Comprobar la lista sin conexión', area: 'pruebas', detalle: 'Verificar que los favoritos siguen disponibles al cerrar la app.', archivos: ['tests/favoritos.test.ts'], depende_de: ['consultar'] },
  ];
  const decisiones = {
    lenguaje: 'TypeScript', stack: 'Svelte', gestor: 'Bun', comando_correr: 'bun run dev', test_command: 'bun test',
    motivo: 'El proyecto ya usa estas herramientas.', skills: [],
    otras: [{ tema: 'Datos sin conexión', eleccion: 'Guardar en el dispositivo', motivo: 'La lista se puede abrir sin internet.' }],
  };

  function objetivo(id: string, titulo: string, estados: EstadoTarea[], pausado = false): ObjetivoPersistente {
    return {
      id, titulo, creado_en: fecha, pausado, cancelado: false, vencido: false,
      estado: pausado ? 'pausado' : estados.every(e => e === 'verificada') ? 'verificado'
        : estados.includes('esperando_aprobacion') ? 'esperando_operador' : 'en_curso',
      politica: { modo: 'supervisado', intentos_por_agente: 1, intentos_totales: 1, sustituciones: 0, estancamiento: 1 },
      invocaciones_reservadas: 1, revision_plan: 1, avisos: [], cuenta_codex: 'ensayo',
      tareas: estados.map((estado, i) => ({
        id: fases[i].id, estado, criterio: fases[i].detalle, intentos: 1, intentos_agente: 1, intentos_totales: 1,
        depende_de: fases[i].depende_de ?? [], revision_manual: false, archivos_aceptacion: [], agentes: ['codex'],
        motivo: i === 0 ? 'Este aviso viejo ya no corresponde.'
          : i === 1 && (pausado || estado === 'esperando_aprobacion') ? 'La última revisión quedó a medias.' : '',
        plan_fase: { ...fases[i], pasos: [] },
      })),
    };
  }

  let objetivos: ObjetivoPersistente[] = estado === 'marcha' || estado === 'detenido'
    ? [objetivo('favoritos', 'Senderos favoritos sin conexión', ['verificada', necesitaFase ? 'esperando_aprobacion' : 'en_curso', 'pendiente'], estado === 'detenido' && !necesitaFase),
      objetivo('anterior', 'Mapa con puntos de interés', ['verificada', 'verificada', 'verificada'])]
    : estado === 'proyectos'
      ? [objetivo('favoritos', 'Senderos favoritos sin conexión', ['verificada', 'en_curso', 'pendiente']),
        objetivo('anterior', 'Lista de libros disponibles', ['verificada', 'verificada', 'verificada'])]
      : [];
  iniciarAccesibilidad();
  authFde.usuario = { id: 'ensayo', nombre: 'Ensayo', correo: 'prueba@quimera.local', github: 'ensayo', nombreGithub: 'Ensayo', esFde: true } as typeof authFde.usuario;
  proyectos.lista = lista;
  proyectos.cargado = true;
  tareasUI.objetivos = objetivos;
  tareasUI.cargado = true;
  if (lista[0] && !['inicio', 'proyectos'].includes(estado)) chats.activoProyectoId = lista[0].id;
  for (const [i, o] of objetivos.entries()) {
    const proyectoId = estado === 'proyectos' ? `proyecto-${i + 1}` : 'proyecto-1';
    const chat = chats.porProyecto[proyectoId] ??= {
      proyectoId, creadoEn: fecha, actualizadoEn: fecha, mensajes: [],
    };
    chat.mensajes.push({ id: `mensaje-${o.id}`, rol: 'asistente', texto: '', creadoEn: fecha, objetivoId: o.id });
  }

  type Args = { proyectoId?: string; repo?: string; accion?: string; proveedor?: string; datos?: { id?: string; tarea?: string }; fasesEditadas?: FasePrevista[] };
  const llamadas: { comando: string; args?: Args }[] = [];
  const demoras = new Map<string, Promise<void>>();
  const fallos = new Map<string, string>();
  if (estado === 'error') fallos.set('coordinador_preparar:proyecto-1', 'No se pudo preparar la carpeta del proyecto.');
  Object.assign(window, {
    ensayoCoordinar: { llamadas, demoras, fallos },
    async responderEnsayoCoordinar(comando: string, args?: Args) {
      llamadas.push({ comando, args });
      const clave = [comando, args?.accion ?? args?.proyectoId].filter(Boolean).join(':');
      const demora = demoras.get(clave);
      if (demora) await demora;
      const fallo = fallos.get(clave);
      if (fallo) { fallos.delete(clave); throw new Error(fallo); }

      switch (comando) {
        case 'coordinador_preparar': return {
          repo: args?.repo || '/ejemplos/coordinar/1', base_commit: base, comando_pruebas: 'bun test',
          archivos_codigo: ['src/favoritos.ts'], archivos_pruebas: ['tests/favoritos.test.ts'],
        };
        case 'agentes_registro': return [{ id: 'codex', nombre: 'Codex', instalado: true, estado_sesion: 'sesion_activa', planifica: true }];
        case 'cuentas_agente_listar': return args?.proveedor === 'codex'
          ? [{ id: 'ensayo', nombre: 'Cuenta de ensayo', ruta: '/ejemplos/cuentas/ensayo', elegida: true, predeterminada: true, sesion_iniciada: true }]
          : [];
        case 'api_keys_listar': return [];
        case 'inspector_arbol': return { entradas: [], limitado: false };
        case 'inspector_contenido': return '';
        case 'biblioteca': return {
          fuente: 'Ensayo', actualizadoEn: 0, desdeCache: false, totalCatalogo: 0, totalFiltrados: 0,
          pagina: 1, totalPaginas: 1, items: [], categorias: [], conteos: {},
          proyectoId: 'proyecto-1', ubicacion: '/ejemplos', total: 0, totalActivos: 0,
          elementos: [], revisiones: [], compatibilidadAgentes: [], avisos: [],
        };
        case 'mejorar_prompt_fases': return { prompt: pedido, datos_faltantes: [], palabras_skills: [] };
        case 'planificar_decisiones': return { fases, decisiones };
        case 'crear_objetivo_por_fases': {
          const creado = objetivo('nuevo', pedido, ['pendiente', 'pendiente', 'pendiente'], true);
          objetivos = [...objetivos.filter(o => o.id !== creado.id), creado];
          return creado;
        }
        case 'objetivos': {
          if (args?.accion === 'listar') return objetivos;
          if (args?.accion === 'listar_si_cambio') return { version: JSON.stringify(objetivos), objetivos };
          const plan = objetivos.find(o => o.id === args?.datos?.id);
          if (!plan) return null;
          if (args?.accion === 'pausar' || args?.accion === 'continuar' || args?.accion === 'reanudar_fase') {
            const pausado = args.accion === 'pausar';
            const actualizado: ObjetivoPersistente = {
              ...plan, pausado, estado: pausado ? 'pausado' : 'en_curso',
              tareas: plan.tareas.map((t, i) => (args.datos?.tarea === t.id || i === 0 && t.estado === 'pendiente')
                ? { ...t, estado: 'en_curso' } : t),
            };
            objetivos = objetivos.map(o => o.id === plan.id ? actualizado : o);
            return actualizado;
          }
          return plan;
        }
        default: return null;
      }
    },
  });
  usarNavegacion().irSeccion('coordinar');

  function mostrarCaso(nodo: HTMLElement) {
    if (!['proyectos', 'plan'].includes(estado)) return;
    let pedidoIngresado = false;
    const observador = new MutationObserver(() => {
      if (estado === 'proyectos') {
        const elegir = nodo.querySelector<HTMLButtonElement>('[data-elegir-proyecto]');
        if (!elegir) return;
        observador.disconnect();
        elegir.click();
        return;
      }
      const campo = nodo.querySelector<HTMLTextAreaElement>('textarea[aria-label="Pedido"]');
      if (campo && !pedidoIngresado) {
        pedidoIngresado = true;
        campo.value = pedido;
        campo.dispatchEvent(new Event('input', { bubbles: true }));
        return;
      }
      const botones = [...nodo.querySelectorAll<HTMLButtonElement>('.coordinar-pagina button')];
      const preparar = botones.find(b => b.textContent?.trim() === 'Preparar el plan' && !b.disabled);
      if (preparar) {
        preparar.click();
        return;
      }
      const permiso = [...nodo.querySelectorAll<HTMLInputElement>('.preparacion input[type="checkbox"]')]
        .find(input => input.parentElement?.textContent?.includes('Autorizo'));
      if (permiso && !permiso.checked) permiso.click();
      const planificar = botones.find(b => b.textContent?.trim() === 'Planificar' && !b.disabled);
      if (planificar) {
        observador.disconnect();
        planificar.click();
      }
    });
    observador.observe(nodo, { subtree: true, childList: true, attributes: true, characterData: true });
    return { destroy: () => observador.disconnect() };
  }
</script>

<div class="app-shell" use:mostrarCaso><Principal /></div>

<style>
  .app-shell { display:flex; height:100dvh; overflow:hidden; }
</style>
