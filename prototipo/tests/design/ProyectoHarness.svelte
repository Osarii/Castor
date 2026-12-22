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
  const pasosEjemplo = ([['pensamiento', 'Revisa el plan', 0, 30, 'implementador'], ['lectura', 'Lee el proyecto', 34, 36, 'implementador'], ['edicion', 'instalador.rs', 72, 60, 'implementador'], ['edicion', 'biblioteca.rs', 96, 40, 'implementador'], ['comando', 'bun test', 142, 36, 'implementador'], ['comando', 'preparar instalador', 180, 20, 'implementador']] as const)
    .map(([tipo, titulo, s, dur, rol], i) => ({ id: `p${i}`, ts: inicio + s * 1000, tipo, titulo, ruta: tipo === 'edicion' || tipo === 'lectura' ? `src/${titulo}` : null, comando: tipo === 'comando' ? titulo : null,
      duracion_ms: dur * 1000, fallo: false, en_curso: vivo && i === 5, cuerpo: tipo === 'comando' && i === 4 ? '23 pass\n0 fail' : null, codigo_salida: tipo === 'comando' ? 0 : null, agente: 'codex', rol }));
  extras.actividad_corrida = datos => ({ pasos: pasosEjemplo.slice(Number(datos?.desde ?? 0)), total: pasosEjemplo.length, paso_vivo: vivo ? { tipo: 'comando', inicio_ms: inicio + 180_000, agente: 'codex', rol: 'implementador' } : null, ultimo_evento_ms: inicio + 200_000 });
  extras.instalacion_stack_estado = () => ({ estado: '', paquetes: 0 });
  extras.fase_evidencia = datos => ({ evidence: { run_id: datos?.runId, status: 'VERIFIED', receipts: [{ agent: 'codex', role: 'implementer', exit_code: 0, start_ms: inicio, end_ms: inicio + 200_000 }], audit_verdict: 'PASS', changed_files: ['src/instalador.rs'], file_diffs: [{ path: 'src/instalador.rs', added_lines: 3, removed_lines: 1, truncated: false, patch: '@@ -1,3 +1,5 @@\n pub fn preparar() {\n-    copiar();\n+    incluir();\n+    firmar();\n+    guardar();\n }' }], extra: { arranque_fase: 'Voy a preparar el instalador y probarlo.', comparacion_fase: 'El instalador abre y la biblioteca se ve completa.' } }, captures: [], before: null, after: null });
  extras.proyecto_cierre = () => ({ estado: consulta.get('cierre') ?? 'terminado', resumen: '## Qué se construyó\nUn reproductor de audiolibros con biblioteca, marcadores y velocidad.\n\n## Cómo se comprobó\nSe abrió la aplicación y se escuchó un capítulo completo.', espera: null, error: consulta.get('cierre') === 'fallido' ? 'No se pudo abrir la página de la biblioteca.' : null, paso: 1, total: 3, web: true, humo_superado: true,
    pasos: [{ titulo: 'Biblioteca', explicacion: 'Se ven los libros.', ruta: '/', estado: 'funciono', captura: null, respuesta: null, error: null }] });
  localStorage.setItem('castor:tablero:p0', JSON.stringify({ vistaTablero: tab === 'tablero' ? 'tablero' : 'lista', manuales: tab === 'tablero' ? [{ id: 'x', texto: 'Cambiar la voz del narrador', comentarios: ['Probar una más grave.'] }, { id: 'y', texto: 'Escribir la ayuda', comentarios: [] }] : [] }));
  localStorage.setItem('quimera:inspector', String(consulta.has('inspector')));
  iniciarAccesibilidad();
  document.documentElement.dataset.theme = tema;
  authFde.usuario = { id: 'u', correo: 'prueba@quimera.local', nombre: 'Osarii', github: 'osarii', nombreGithub: 'Osarii', esFde: true } as typeof authFde.usuario;
  proyectos.lista = proyectosEjemplo.map((p, i) => i ? p : { ...p, nombre: 'Vigilia de libros', base_commit: 'a1b2c3d4e5f6', repo: '/ejemplo/vigilia' });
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
  else irProyecto('p0', tab === 'portada' ? 'lienzo' : tab === 'cambios' ? 'diff' : tab === 'tablero' ? 'fases' : tab as 'fases' | 'diseno' | 'codigo' | 'chat');
</script>

<div class="app-shell"><Principal /></div>

<style>
  .app-shell { display:flex; height:100dvh; overflow:hidden; }
</style>
