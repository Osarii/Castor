<script lang="ts">
  import '@fontsource/barlow-condensed/600.css';
  import '@fontsource/barlow-condensed/700.css';
  import '@fontsource/dm-sans/400.css';
  import '@fontsource/dm-sans/500.css';
  import '@fontsource/dm-sans/600.css';
  import '@fontsource/dm-sans/700.css';
  import { emit } from '@tauri-apps/api/event';
  import '../../src/app.css';
  import { iniciarAccesibilidad } from '../../src/lib/estado/accesibilidad.svelte';
  import { authFde } from '../../src/lib/estado/authEscritorio.svelte';
  import { chats, proyectos, tareasUI } from '../../src/lib/estado';
  import { usarNavegacion } from '../../src/lib/estado/navegacion.svelte';
  import Principal from '../../src/lib/shell/Principal.svelte';
  import type { ObjetivoPersistente, EstadoTarea } from '../../src/lib/modulos/persistente/contrato';
  import type { Proyecto } from '../../src/lib/tipos';
  import { pedidoApp, type TipoApp } from '../../src/lib/modulos/apps/nuevaAppModelo';

  type Caso = { id: string; nombre: string; tipo: TipoApp; fases: EstadoTarea[] };
  const estado = new URLSearchParams(location.search).get('estado') ?? 'trabaja';
  const listas = (n: number) => Array<EstadoTarea>(n).fill('verificada');
  const activas: Caso[] = [
    { id: 'vigilia', nombre: 'Vigilia de libros', tipo: 'escritorio', fases: [...listas(5), estado === 'alerta' ? 'esperando_aprobacion' : 'en_curso'] },
    { id: 'partidos', nombre: 'Agenda de partidos', tipo: 'web', fases: [...listas(2), 'en_curso', 'pendiente', 'pendiente'] },
    { id: 'mapa', nombre: 'Mapa de senderos', tipo: 'movil', fases: ['verificada', 'fallida', 'pendiente'] },
  ];
  const terminadas: Caso[] = [
    { id: 'lecturas', nombre: 'Lecturas de ida y vuelta', tipo: 'escritorio', fases: listas(6) },
    { id: 'cuentas', nombre: 'Cuentas de la casa', tipo: 'web', fases: listas(5) },
    { id: 'recetas', nombre: 'Recetas de la semana', tipo: 'movil', fases: listas(3) },
    { id: 'archivo', nombre: 'Archivo de fotografías', tipo: 'terminal', fases: listas(4) },
  ];
  const casos = estado === 'vacio' ? [] : [...(estado === 'reposo' ? [] : activas), ...terminadas];
  const titulos = ['Datos', 'Pantalla principal', 'Búsqueda', 'Ajustes', 'Pruebas', 'Instaladores para Mac y Windows'];
  const fecha = (i: number) => new Date(Date.UTC(2026, 11, 20, 16 - i)).toISOString();
  const objetivos: ObjetivoPersistente[] = casos.map(({ id, nombre, tipo, fases }, i) => ({
    id: `plan-${id}`, titulo: nombre, creado_en: fecha(i), pausado: false, cancelado: false, vencido: false,
    estado: fases.includes('esperando_aprobacion') ? 'esperando_operador'
      : fases.includes('en_curso') ? 'en_curso' : fases.includes('fallida') ? 'bloqueado' : 'verificado',
    politica: { modo: 'supervisado', intentos_por_agente: 2, intentos_totales: 3, sustituciones: 1, estancamiento: 2 },
    invocaciones_reservadas: 1, revision_plan: 1, avisos: [],
    tareas: fases.map((estado, f) => ({
      id: `fase-${f + 1}`, estado, criterio: f === 0 ? pedidoApp(nombre, titulos[f], tipo) : titulos[f],
      intentos: 1, intentos_agente: 1, intentos_totales: 1, depende_de: [], revision_manual: false,
      archivos_aceptacion: [], agentes: ['codex'], motivo: '',
      plan_fase: { id: `fase-${f + 1}`, titulo: titulos[f], area: 'frontend', detalle: '', archivos: [], pasos: [] },
    })),
  }));

  iniciarAccesibilidad();
  authFde.usuario = { id: 'ensayo', correo: 'prueba@quimera.local', nombre: 'Osarii', github: 'osarii', nombreGithub: 'Osarii', esFde: true } as typeof authFde.usuario;
  proyectos.lista = casos.map(({ id, nombre }, i): Proyecto => ({
    id, nombre, iniciales: nombre[0], color: 'var(--txt)', estado: objetivos[i].estado === 'verificado' ? 'ok' : 'curso',
    estadoTexto: '', subtitulo: '', x: 0, y: 0, resumen: { texto: '', pasos: 0, filas: [] },
    etapas: [], tareas: [], dispositivo: '', repo: `/ejemplos/apps/${id}`,
  }));
  proyectos.cargado = true;
  tareasUI.objetivos = objetivos;
  tareasUI.cargado = true;
  for (const [i, { id }] of casos.entries()) {
    chats.porProyecto[id] = { proyectoId: id, creadoEn: fecha(i), actualizadoEn: fecha(i),
      mensajes: [{ id: `mensaje-${id}`, rol: 'asistente', texto: '', creadoEn: fecha(i), objetivoId: objetivos[i].id }] };
  }

  const pedidos: { comando: string; accion?: string; datos?: unknown }[] = [];
  const permisos = new Set<string>();
  Object.assign(window, {
    pedidos,
    responderEnsayoApps(comando: string, args?: { accion?: string; datos?: Record<string, unknown>; repo?: string }) {
      pedidos.push({ comando, ...args });
      if (comando === 'objetivos' && args?.accion === 'listar') return objetivos;
      if (comando === 'objetivos' && args?.accion === 'listar_si_cambio') return { version: '1', objetivos };
      if (comando === 'dependencias_plan') return {
        commit: 'ejemplo', aprobado: permisos.has(args?.repo ?? ''), personalizado: false, requiere_revision: true, red: true,
        comandos: ['bun install'], limpieza: [], plan: {
          pasos: [{ ecosistema: 'Bun', carpeta: '', instalar: 'bun install', pruebas: 'bun test', ejecuta_codigo_al_instalar: true }],
          ignorar: ['node_modules'], faltantes: [],
        },
      };
      if (comando === 'dependencias_confirmar') {
        permisos.add(args?.repo ?? '');
        return 'ejemplo';
      }
      if (comando === 'preparacion_estado') return { presente: false, aprobado: false };
      if (comando === 'estado_carpeta') return { estado: 'repositorio' };
      if (comando === 'preparar_carpeta') return { estado: 'repositorio', creado: true };
      if (comando === 'plugin:path|resolve_directory') return '/ejemplos';
      if (comando === 'plugin:dialog|open') return '/ejemplos/apps/plantilla';
      if (comando === 'agentes_registro') return [{
        id: 'codex', nombre: 'Codex', instalado: true, estado_sesion: 'sesion_activa',
        lee: true, escribe: true, sandbox: true, recibos: true, planifica: true, api: false,
      }];
      if (['api_keys_listar', 'cuentas_agente_listar'].includes(comando)) return [];
      if (comando === 'apps') {
        if (args?.accion === 'carpetas') return (args.datos?.rutas as string[]).map(ruta => ({ ruta, canonica: ruta, esApp: true }));
        if (args?.accion === 'manifiesto') return {
          base_commit: 'ejemplo',
          manifiesto: { tipo: 'web-servidor', red: false, preparar: [['bun', 'install']], probar: ['bun', 'test'],
            arrancar: { argv: ['bun', 'run', 'dev'], url: 'http://127.0.0.1:3000' } },
        };
        if (args?.accion === 'doctor') return { mensaje: 'La app puede ejecutarse.', dependencias: [{ nombre: 'Bun', presente: true, recomendado: true }] };
        if (args?.accion === 'explicar') return { resumen: 'Se agregó búsqueda por título.', archivos: ['src/busqueda.ts'] };
        if (args?.accion === 'explorar') return {
          fuente: 'GitHub', fecha: Date.UTC(2026, 11, 20) / 1000, total: 1, ...args.datos,
          archivos: [{ ruta: 'README.md', tipo: 'blob', tamano: 25 }],
        };
        if (args?.accion === 'leer_archivo') return { ruta: args.datos?.ruta, contenido: '# Proyecto de muestra' };
        if (args?.accion === 'probar') {
          const id = 'corrida-ejemplo';
          void emit('apps-salida', { id, canal: 'stdout', texto: 'La app está lista.' });
          return { id, url: 'http://127.0.0.1:3000' };
        }
        if (args?.accion === 'detener') {
          void emit('apps-fin', { id: args.datos?.id });
          return {};
        }
        if (args?.accion === 'probar_tests') return { paso: true, codigo: 0, stdout: 'Pruebas correctas', stderr: '' };
        if (args?.accion === 'preparar') return { mensaje: 'Dependencias listas.' };
        if (['abrir_preview', 'crear'].includes(args?.accion ?? '')) return {};
      }
      return null;
    },
  });
  usarNavegacion().irSeccion('apps');

  function abrirDetalle(nodo: HTMLElement) {
    if (estado !== 'detalle') return;
    const observador = new MutationObserver(() => {
      const fila = nodo.querySelector<HTMLButtonElement>('[data-app-id="lecturas"]');
      if (!fila) return;
      observador.disconnect();
      fila.click();
    });
    observador.observe(nodo, { subtree: true, childList: true, attributes: true, attributeFilter: ['data-app-id'] });
    return { destroy: () => observador.disconnect() };
  }
</script>

<div class="app-shell" use:abrirDetalle><Principal /></div>

<style>
  .app-shell { display:flex; height:100dvh; overflow:hidden; }
</style>
