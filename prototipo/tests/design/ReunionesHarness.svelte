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
  import { proyectos, propuesta, reuniones, tareasUI } from '../../src/lib/estado';
  import { usarNavegacion } from '../../src/lib/estado/navegacion.svelte';
  import Principal from '../../src/lib/shell/Principal.svelte';
  import { mapearPropuesta, mapearReuniones, type DetalleSesion } from '../../src/lib/servicios/tauri/mapeo';
  import { servicioEscucha, type ReporteEscucha } from '../../src/lib/servicios/escucha';

  const estado = new URLSearchParams(location.search).get('estado') ?? 'transcripcion';
  const esError = estado === 'error' || estado.endsWith('-error');
  const esVacio = estado === 'vacio' || estado === 'reportes-vacio';
  const esReportes = estado.startsWith('reportes') || estado === 'detalle';

  const sesiones = esVacio ? [] : [
    { id: 'reunion-cafe-altura', creada: '2026-12-20T15:30:00Z', cliente: { nombre: 'Café Altura' }, estado: 'pendiente', hallazgos: 3, contradicciones: 1 },
    { id: 'reunion-clinica-valle', creada: '2026-12-18T20:15:00Z', cliente: { nombre: 'Clínica del Valle' }, estado: 'pendiente', hallazgos: 1, contradicciones: 0 },
    { id: 'reunion-ferreteria-sur', creada: '2026-12-15T17:00:00Z', cliente: { nombre: 'Ferretería del Sur' }, estado: 'pendiente', hallazgos: 1, contradicciones: 0 },
  ];
  const sinAvisos = 'En ruta no queremos avisos. Con la lista de entregas alcanza.';
  const conAvisos = 'Sí ocupamos un aviso si cambia la dirección después de que sale el pedido.';
  const turnos = [
    { quien: 'emp', texto: 'Los repartidores ocupan ver las entregas del día en una sola pantalla.', t: '00:01' },
    { quien: 'fde', texto: 'Podemos abrir con la ruta de hoy y dejar el historial aparte. ¿Ocupan avisos durante el reparto?', t: '00:12' },
    { quien: 'emp', texto: sinAvisos, t: '00:24' },
    { quien: 'emp', texto: conAvisos, t: '00:33' },
    { quien: 'fde', texto: 'Entonces la ruta de hoy va primero y solo avisamos si cambia la dirección. ¿Lo probamos con la ruta del lunes?', t: '00:45' },
    { quien: 'emp', texto: 'Sí, probemos con la ruta del lunes y revisemos cómo les fue al cierre del día.', t: '00:58' },
  ];
  const detalleReunion: DetalleSesion = {
    estado: 'pendiente',
    proyecto_id: null,
    sesion: {
      ...sesiones[0],
      dispositivo: { id: 'ensayo' },
      transcripcion: { turnos },
      requisitos: { items: [
        { tipo: 'requisito', texto: 'Abrir la aplicación con la ruta y las entregas del día.' },
        { tipo: 'contradiccion', texto: 'Se pidió evitar avisos en ruta y luego avisar cuando cambie una dirección.', cita: sinAvisos, cita2: conAvisos, pregunta: '¿El aviso aplica solo a cambios de dirección?' },
        { tipo: 'proceso', texto: 'Probar los avisos con la ruta del lunes y revisar al cierre.' },
      ] },
    },
  };
  const detallePorCliente: Record<string, { solicitud: string; acuerdo: string }> = {
    'reunion-clinica-valle': { solicitud: 'En recepción ocupamos filtrar las citas por sucursal.', acuerdo: 'Agreguemos un selector de sede encima de la agenda.' },
    'reunion-ferreteria-sur': { solicitud: 'Las cantidades de la bodega se ven muy pequeñas.', acuerdo: 'Probemos con texto más grande en la tabla de inventario.' },
  };
  function detalleDe(id?: string): DetalleSesion {
    const sesion = sesiones.find(sesion => sesion.id === id);
    if (!sesion || estado === 'detalle-error') throw new Error('No se pudo leer la transcripción.');
    const ejemplo = detallePorCliente[sesion.id];
    if (!ejemplo) return detalleReunion;
    return { ...detalleReunion, sesion: {
      ...sesion,
      dispositivo: { id: 'ensayo' },
      transcripcion: { turnos: [
        { quien: 'emp', t: '00:01', texto: ejemplo.solicitud },
        { quien: 'fde', t: '00:08', texto: ejemplo.acuerdo },
      ] },
      requisitos: { items: [{ tipo: 'requisito', texto: ejemplo.acuerdo }] },
    } };
  }

  const camposReporte = {
    fde_id: 'ensayo', mission: null, trabajo_id: null,
    steps: '', expected: '', version: '', platform: '', name: '', email: '',
    adjuntos: [],
  };
  const reportesEjemplo: ReporteEscucha[] = esVacio ? [] : [
    {
      ...camposReporte,
      id: 'rep-001',
      kind: 'bug',
      title: 'El resumen semanal no suma los pedidos cancelados por el cliente',
      description: 'Al abrir el cierre de semana en Café Altura, el total de pedidos omitió dos cancelaciones hechas el viernes por la tarde.',
      steps: '1. Abrir cierre semanal\n2. Filtrar del 14 al 20 de diciembre\n3. Revisar pedidos cancelados',
      expected: 'El conteo debería incluir todos los estados con su etiqueta correspondiente.',
      status: 'nuevo',
      priority: 'alta',
      notes: '',
      consent: true,
      name: 'Sofía Méndez',
      email: 'sofia@cafealtura.cr',
      version: '1.4.2',
      platform: 'macOS',
      creado: '2026-12-20T16:10:00Z',
      actualizado: '2026-12-20T16:10:00Z',
      history: [{ status: 'nuevo', at: '2026-12-20T16:10:00Z' }],
    },
    {
      ...camposReporte,
      id: 'rep-002',
      kind: 'recomendacion',
      title: 'Permitir filtrar citas por sucursal desde la cabecera',
      description: 'Ayudaría mucho en recepción poder cambiar de sede sin volver al menú de ajustes.',
      status: 'en_revision',
      priority: 'media',
      notes: 'Revisar con el equipo de Clínica del Valle.',
      consent: false,
      creado: '2026-12-19T12:00:00Z',
      actualizado: '2026-12-19T14:00:00Z',
      history: [{ status: 'nuevo', at: '2026-12-19T12:00:00Z' }, { status: 'en_revision', at: '2026-12-19T14:00:00Z' }],
    },
    {
      ...camposReporte,
      id: 'rep-003',
      kind: 'experiencia',
      title: 'La tabla de bodega se lee más clara con fuente más grande',
      description: 'Después de la última actualización, los textos de cantidades ya no se ven apretados.',
      status: 'resuelto',
      priority: 'baja',
      notes: 'Cerrado tras verificación en 1100×700.',
      consent: false,
      creado: '2026-12-15T09:00:00Z',
      actualizado: '2026-12-16T11:30:00Z',
      history: [{ status: 'nuevo', at: '2026-12-15T09:00:00Z' }, { status: 'resuelto', at: '2026-12-16T11:30:00Z' }],
    },
  ];

  iniciarAccesibilidad();
  authFde.usuario = { id: 'ensayo', correo: 'prueba@quimera.local', nombre: 'Osarii', github: 'osarii', nombreGithub: 'Osarii', esFde: true } as typeof authFde.usuario;
  proyectos.lista = [];
  proyectos.cargado = true;
  tareasUI.objetivos = [];
  tareasUI.cargado = true;
  reuniones.lista = estado === 'error' ? [] : mapearReuniones({ sesiones });
  reuniones.cargado = estado !== 'error';
  reuniones.error = estado === 'error' ? { tipo: 'sin_conexion', mensaje: 'No se pudo conectar con el servidor de reuniones.' } : null;

  if (!esReportes && sesiones.length && !esError) {
    const ejemplo = mapearPropuesta(detalleReunion);
    const porAclarar = ejemplo?.datos.find(dato => dato.paso === 'contradicciones');
    if (porAclarar) porAclarar.dd = '1 contradicción';
    propuesta.datos = ejemplo;
  }
  if (esReportes) {
    servicioEscucha.listarReportes = async () => {
      if (esError) throw new Error('No se pudo consultar la bandeja.');
      return structuredClone(reportesEjemplo);
    };
  }

  Object.assign(window, {
    responderEnsayoReuniones(comando: string, args?: { id?: string }) {
      if (comando === 'obtener_transcripcion') return detalleDe(args?.id);
      if (comando === 'listar_reuniones') {
        if (estado === 'error') throw new Error('El servidor de reuniones no respondió.');
        return { sesiones };
      }
      if (comando === 'objetivos') return [];
      if (comando === 'agentes_registro') return [];
      if (['api_keys_listar', 'cuentas_agente_listar'].includes(comando)) return [];
      return null;
    },
  });

  usarNavegacion().irSeccion(esReportes ? 'escucha' : 'reuniones');

  function abrirEstado(nodo: HTMLElement) {
    const selector = {
      detalle: 'nav[aria-label="Reportes por responder"] li:not([aria-current="true"]) [data-fila]',
      puntos: 'button[role="tab"]:last-child',
      contradicciones: 'button[aria-expanded="false"][aria-controls]',
      propuesta: '.propuesta-ficha summary',
    }[estado];
    if (!selector) return;
    const observador = new MutationObserver(() => {
      const control = [...nodo.querySelectorAll<HTMLElement>(selector)].find(elemento =>
        estado !== 'contradicciones' || elemento.textContent?.includes('Contradicciones'));
      if (!control) return;
      observador.disconnect();
      control.click();
      if (estado === 'propuesta') control.scrollIntoView({ block: 'center' });
    });
    observador.observe(nodo, { childList: true, subtree: true });
    return { destroy: () => observador.disconnect() };
  }
</script>

<div class="app-shell" use:abrirEstado><Principal /></div>

<style>
  .app-shell { display: flex; height: 100dvh; overflow: hidden; }
</style>
