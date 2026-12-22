<script lang="ts">
  // Ensayo del proyecto abierto. ?estado=trabaja|alerta|listo|vacio&varias=1&tab=portada|chat|fases|diseno|codigo&tema=dark|light
  // `cambiar('trabaja' | 'alerta' | 'lista')` pasa el proyecto de un estado a otro.
  import '../../src/app.css';
  import { iniciarAccesibilidad } from '../../src/lib/estado/accesibilidad.svelte';
  import { authFde } from '../../src/lib/estado/authEscritorio.svelte';
  import { chats, proyectos, tareasUI } from '../../src/lib/estado';
  import { usarNavegacion } from '../../src/lib/estado/navegacion.svelte';
  import { pedirChat } from '../../src/lib/modulos/proyecto/cabeceraProyectoModelo';
  import Principal from '../../src/lib/shell/Principal.svelte';
  import { extras, objetivosEjemplo, portada, proyectosEjemplo, tema } from './hoyFixture';

  const consulta = new URLSearchParams(location.search);
  const caso = consulta.get('estado') ?? 'trabaja', tab = consulta.get('tab') ?? 'portada';
  const inicio = Date.now() - 205_000, vivo = caso === 'trabaja';
  extras.estado_git = () => ({ rama: 'main', cambios: 4, adelante: 2, atras: 0 });
  extras.escritorio_fases = () => null;
  extras.preparacion_estado = () => ({ presente: consulta.has('preparacion'), aprobado: false, hash: 'abc123', preparacion: ['bun install'], limpieza: [], red: true, timeout_segundos: 300, commit: 'a1b2c3d' });
  extras.dependencias_estado = () => null;
  // Diseño: &pagina=si carga una página de mentira; =quieta dice que no está corriendo; sin nada, no hay página.
  const pagina = consulta.get('pagina'), notas: Record<string, unknown>[] = [];
  let ventana = [1000, 700], sesion = 0;
  const libros = Array.from({ length: 6 }, (_, i) => ({ x: 70 + i * 146, y: 230, width: 126, height: 190 }));
  const elemento = (i: number) => ({ node: i + 1, parent: null, tag: 'img', selector: `#libro-${i + 1}`, attributes: {}, text: '', html: `<img id="libro-${i + 1}">`, rect: libros[i], computed: { color: 'rgb(30,34,46)', 'font-size': '16px', padding: '0px' }, inline: '' });
  function foto() {
    const [width, height] = ventana, c = document.createElement('canvas'), g = c.getContext('2d')!;
    c.width = width; c.height = height;
    g.fillStyle = 'rgb(251,250,247)'; g.fillRect(0, 0, width, height);
    g.fillStyle = 'rgb(34,38,46)'; g.font = '700 46px sans-serif'; g.fillText('Tu biblioteca', 70, 110);
    g.font = '20px sans-serif'; g.fillText('Seguí donde quedaste', 70, 150);
    libros.forEach((l, i) => { g.fillStyle = `hsl(${i * 47} 18% 76%)`; g.fillRect(l.x, l.y, l.width, l.height); });
    return { session_id: String(++sesion), url: 'http://127.0.0.1:5173/', title: 'Vigilia de libros', width, height, elements: libros.map((_, i) => elemento(i)), paint: [], capabilities: ['cdp'], screenshot: c.toDataURL().split(',')[1] };
  }
  // &puente: habla con el motor real de Diseño sobre una copia de prueba (solo en este equipo).
  if (consulta.has('puente')) extras.design_mode = async args => {
    const r = await (await fetch('http://127.0.0.1:5198', { method: 'POST', body: JSON.stringify(args) })).json();
    if (r.err) throw r.err;
    return r.ok;
  };
  else extras.design_mode = args => {
    const { action, data = {} } = args as { action: string; data?: Record<string, never> };
    if (action === 'open') return { page: pagina === 'si' ? foto() : null, server_running: pagina === 'si', dev_command: pagina ? 'bun run dev' : null };
    if (action === 'viewport') ventana = [data.width, data.height];
    if (action === 'annotate') { notas.push({ id: `n${notas.length}`, page_url: 'http://127.0.0.1:5173/', element: elemento(1), comment: data.comment, status: 'pending' }); return notas.at(-1); }
    if (action === 'annotations') return structuredClone(notas);
    if (action === 'inspect') return { element: elemento(1), styles: {} };
    if (action === 'files') return ['src/App.svelte', 'src/biblioteca.rs', 'src/estilos.css'].map(path => ({ path, bytes: 100 }));
    if (action === 'read_file') return '<h1>Tu biblioteca</h1>';
    if (action === 'captures' || action === 'operations') return [];
    if (action === 'tabs') return [{ id: 'a', title: 'Biblioteca', url: 'http://127.0.0.1:5173/', active: true }, ...(consulta.has('pestanas') ? [{ id: 'b', title: 'Ajustes', url: 'http://127.0.0.1:5173/ajustes', active: false }] : [])];
    if (action === 'protection_status' || action === 'protection_enabled') return { engine: 'x', enabled: true, checked: 12, adblock_blocked: 3, policy_blocked: 1, allowed: 8, custom_rules: '', hosts: [] };
    if (action === 'poll' ) return null;
    if (action === 'preview_probe') return false;
    if (['navigate', 'refresh', 'input', 'viewport', 'history_back', 'history_forward', 'tab_new', 'tab_switch', 'tab_close'].includes(action)) return foto();
    return true;
  };
  const pasosEjemplo = ([['pensamiento', 'Revisa el plan', 0, 30, 'implementador'], ['lectura', 'Lee el proyecto', 34, 36, 'implementador'], ['edicion', 'instalador.rs', 72, 60, 'implementador'], ['edicion', 'biblioteca.rs', 96, 40, 'implementador'], ['comando', 'bun test', 142, 36, 'implementador'], ['comando', 'preparar instalador', 180, 20, 'implementador']] as const)
    .map(([tipo, titulo, s, dur, rol], i) => ({ id: `p${i}`, ts: inicio + s * 1000, tipo, titulo, ruta: tipo === 'edicion' || tipo === 'lectura' ? `src/${titulo}` : null, comando: tipo === 'comando' ? titulo : null,
      duracion_ms: dur * 1000, fallo: false, en_curso: vivo && i === 5, cuerpo: tipo === 'comando' && i === 4 ? '23 pass\n0 fail' : null, codigo_salida: tipo === 'comando' ? 0 : null, agente: 'codex', rol }));
  extras.actividad_corrida = datos => ({ pasos: pasosEjemplo.slice(Number(datos?.desde ?? 0)), total: pasosEjemplo.length, paso_vivo: vivo ? { tipo: 'comando', inicio_ms: inicio + 180_000, agente: 'codex', rol: 'implementador' } : null, ultimo_evento_ms: inicio + 200_000 });
  extras.instalacion_stack_estado = () => ({ estado: '', paquetes: 0 });
  extras.fase_evidencia = datos => ({ evidence: { run_id: datos?.runId, status: 'VERIFIED', receipts: [{ agent: 'codex', role: 'implementer', exit_code: 0, start_ms: inicio, end_ms: inicio + 200_000 }], audit_verdict: 'PASS', changed_files: ['src/instalador.rs'], file_diffs: [{ path: 'src/instalador.rs', added_lines: 3, removed_lines: 1, truncated: false, patch: '@@ -1,3 +1,5 @@\n pub fn preparar() {\n-    copiar();\n+    incluir();\n+    firmar();\n+    guardar();\n }' }], extra: { arranque_fase: 'Voy a preparar el instalador y probarlo.', comparacion_fase: 'El instalador abre y la biblioteca se ve completa.' } }, captures: [], before: null, after: null });
  extras.entrega_pr = datos => datos?.accion === 'candidatos' ? [{ tarea: 'fase-1', mision: 'm1', commit_fase: 'a1b2c3d4' }]
    : { remoto: 'origin', url: 'https://ejemplo.test/vigilia', rama: 'quimera/fase-1', commit: 'a1b2c3d4', rama_base: 'main', sha_base: 'e5f6a7b8', commits: [{ sha: 'a1b2c3d4', asunto: 'Instalador', autor: 'Quimera', verificado: true }], archivos: ['src/instalador.rs'], hooks: [], titulo: 'Instalador', cuerpo: '', huella: 'h' };
  extras.inspector_arbol = datos => ({ limitado: false, entradas: datos?.ruta === 'src'
    ? ['biblioteca.rs', 'instalador.rs', 'voz.rs'].map(nombre => ({ ruta: `src/${nombre}`, nombre, carpeta: false, aviso: null }))
    : [{ ruta: 'src', nombre: 'src', carpeta: true, aviso: null }, { ruta: '.env', nombre: '.env', carpeta: false, aviso: 'Este archivo guarda claves y no se muestra.' }, { ruta: 'README.md', nombre: 'README.md', carpeta: false, aviso: null }] });
  extras.inspector_contenido = () => Array.from({ length: 60 }, (_, i) => i % 6 ? `    paso_${i}(biblioteca);` : `pub fn parte_${i}() {`).join('\n');
  extras.inspector_cambios = extras.inspector_cambios_archivos = () => ([['src/instalador.rs', ' M'], ['src/voz.rs', '??'], ['bun.lock', ' M']] as const).map(([ruta, estado]) => ({ ruta, estado, aviso: null }));
  extras.inspector_diff = () => [{ tipo: 'igual', num_antes: 1, num_despues: 1, contenido: 'pub fn preparar() {' }, { tipo: 'quitada', num_antes: 2, num_despues: null, contenido: '    copiar();' }, { tipo: 'agregada', num_antes: null, num_despues: 2, contenido: '    incluir();' }, { tipo: 'igual', num_antes: 3, num_despues: 3, contenido: '}' }];
  extras.proyecto_cierre = () => ({ estado: consulta.get('cierre') ?? 'terminado', resumen: '## Qué se construyó\nUn reproductor de audiolibros con biblioteca, marcadores y velocidad.\n\n## Cómo se comprobó\nSe abrió la aplicación y se escuchó un capítulo completo.', espera: null, error: consulta.get('cierre') === 'fallido' ? 'No se pudo abrir la página de la biblioteca.' : null, paso: 1, total: 3, web: true, humo_superado: true,
    pasos: [{ titulo: 'Biblioteca', explicacion: 'Se ven los libros.', ruta: '/', estado: 'funciono', captura: null, respuesta: null, error: null }] });
  localStorage.setItem('castor:tablero:p0', JSON.stringify({ vistaTablero: tab === 'tablero' ? 'tablero' : 'lista', manuales: tab === 'tablero' ? [{ id: 'x', texto: 'Cambiar la voz del narrador', comentarios: ['Probar una más grave.'] }, { id: 'y', texto: 'Escribir la ayuda', comentarios: [] }] : [] }));
  localStorage.setItem('quimera:inspector', String(consulta.has('inspector')));
  iniciarAccesibilidad();
  document.documentElement.dataset.theme = tema;
  authFde.usuario = { id: 'u', correo: 'prueba@quimera.local', nombre: 'Osarii', github: 'osarii', nombreGithub: 'Osarii', esFde: true } as typeof authFde.usuario;
  proyectos.lista = proyectosEjemplo.map((p, i) => i ? p : { ...p, nombre: 'Vigilia de libros', base_commit: 'a1b2c3d4e5f6', repo: consulta.has('sincarpeta') ? '' : '/ejemplo/vigilia' });
  proyectos.cargado = true;
  tareasUI.cargado = true;
  const tareas = caso === 'vacio' ? [] : consulta.has('varias') ? [0, 2, 4] : [0];
  const charla = (objetivoId: string) => {
    const m = (n: number, rol: string, texto: string, resto = {}) => ({ id: `${objetivoId}-${n}`, rol, texto, creadoEn: `2026-12-22T09:0${n}:00-06:00`, objetivoId, ...resto });
    const fase = (id: string, criterio: string, depende_de: string[]) => ({ id, criterio, depende_de, variantes: [{ agente: 'codex', manifiesto: { objective: 'Preparar el paquete y probarlo en una máquina limpia.', authorized_files: ['src/instalador.rs', 'src/biblioteca.rs'] } }] });
    return [m(1, 'usuario', 'Quiero que los libros se puedan instalar en la Mac y en Windows.'),
      m(2, 'asistente', 'Lo dividí en dos partes. Revisá el plan antes de empezar.', consulta.has('plan') ? { plan: { solicitud_id: 's', titulo: 'Instaladores', politica: { modo: 'supervisado', intentos_totales: 3 }, tareas: [fase('mac', 'El instalador abre en una Mac limpia.', []), fase('windows', 'El instalador abre en Windows 11.', ['mac'])] } } : {}),
      m(3, 'sistema', 'Proyecto reanudado.'), m(4, 'usuario', '¿Cómo va?'),
      m(5, 'asistente', 'Codex está preparando el instalador de la Mac. Ya pasaron las cinco fases anteriores.', consulta.has('confirma') ? { accionPendiente: { intencion: 'cancelar', objetivoId, estado: 'pendiente' } } : {})];
  };
  for (const [i, p] of proyectosEjemplo.entries()) {
    const ids = i ? (tareas.includes(i) ? [] : [i]) : tareas;
    chats.porProyecto[p.id] = { proyectoId: p.id, creadoEn: '', actualizadoEn: '', mensajes: ids.flatMap(n => consulta.has('sinmensajes') ? [] : charla(objetivosEjemplo[n].id)) } as typeof chats.porProyecto[string];
  }
  tareasUI.objetivos = caso === 'vacio' ? objetivosEjemplo.slice(1) : objetivosEjemplo;

  function cambiar(a: 'trabaja' | 'alerta' | 'lista') {
    const resumen = portada.proyectos[0], objetivo = objetivosEjemplo[0], n = objetivo.tareas.length - 1;
    const fase = a === 'trabaja' ? 'en_curso' : a === 'alerta' ? 'auditoria_incompleta' : 'verificada';
    objetivo.tareas = objetivo.tareas.map((t, i) => i === n ? { ...t, estado: fase } : { ...t, estado: 'verificada' });
    objetivo.tareas = objetivo.tareas.map((t, i) => ({ ...t, id: t.id || `fase-${i + 1}`, ...(a === 'lista' ? { integrada_en: '2026-12-20', rama_fase: null, mision: `m${i}` } : {}) }) as typeof t);
    resumen.fases = resumen.fases.map((f, i) => i === n ? { ...f, estado: a === 'trabaja' ? 'en_curso' : a === 'alerta' ? 'atencion' : 'verificada' } : { ...f, estado: 'verificada' });
    objetivo.estado = a === 'lista' ? 'verificado' : a === 'alerta' ? 'esperando_operador' : 'en_curso';
    resumen.estado = a === 'trabaja' ? 'trabajando' : a === 'alerta' ? 'atencion' : 'terminado';
    resumen.fase_actual = n;
    resumen.agente = a === 'trabaja' ? 'Codex' : undefined;
    resumen.ahora = a === 'trabaja' ? 'Prepara el instalador de la Mac.' : undefined;
    resumen.aviso = a === 'alerta' ? { fase: `fase-${n + 1}`, titulo: 'La revisión quedó incompleta', detalle: 'El trabajo de la fase está guardado. Falta terminar de revisarlo.' } : undefined;
    resumen.acciones = a === 'trabaja' ? [{ accion: 'pausar', usa_cuota: false }] : a === 'alerta' ? [{ accion: 'volver_a_auditar', fase: `fase-${n + 1}`, usa_cuota: true }] : [];
    tareasUI.objetivos = [...objetivosEjemplo];
  }
  Object.assign(window, { cambiar });
  if (caso !== 'vacio') cambiar(caso === 'listo' ? 'lista' : caso === 'alerta' ? 'alerta' : 'trabaja');
  const { irProyecto, irTarea } = usarNavegacion();
  if (tab === 'chat' && tareas.length) { pedirChat('o0'); irTarea('p0', 'o0', 'chat'); }
  else if (tab === "inspector") usarNavegacion().irSeccion("inspector");
  else if (consulta.has('tarea') && tareas.length) irTarea('p0', 'o0', tab === 'cambios' ? 'diff' : tab as 'fases' | 'codigo');
  else irProyecto('p0', tab === 'portada' ? 'lienzo' : tab === 'cambios' ? 'diff' : tab === 'tablero' ? 'fases' : tab as 'fases' | 'diseno' | 'codigo' | 'chat');
</script>

<div class="app-shell"><Principal /></div>

<style>
  .app-shell { display:flex; height:100dvh; overflow:hidden; }
</style>
