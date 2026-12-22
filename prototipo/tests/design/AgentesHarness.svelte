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
  import type { Lectura } from '../../src/lib/modulos/cuotas/modelo';
  import type { FilaConsumo } from '../../src/lib/servicios/consumo';
  import type { EstadoAgente, LlaveAgente } from '../../src/lib/servicios/registroAgentes';
  import type { RespuestaActividadCorrida } from '../../src/lib/servicios/vistaFases';
  import { estado as caso, extras, objetivosEjemplo, pedidos, proyectosEjemplo, tema } from './hoyFixture';

  const consulta = new URLSearchParams(location.search);
  const escenario = ['trabaja', 'varios', 'reposo', 'problemas', 'cargando'].includes(caso) ? caso : 'trabaja';
  const activos = escenario === 'varios' ? 2 : escenario === 'trabaja' ? 1 : 0;
  const problemas = escenario === 'problemas';
  const ahora = Date.now();
  const nombresProyecto = ['Vigilia de libros', 'Atlas de Costa Rica'];
  const titulosFase = [
    'Preparar los instaladores de escritorio y verificar la primera apertura en Mac y Windows',
    'Ordenar las fuentes y verificar las fichas de los cantones de Costa Rica',
  ];
  const modelos = ['GPT-5.4', 'Claude Sonnet 4.6'];
  const ids = ['codex', 'claude'];

  const inventario = (id: string, nombre: string, instalado = true, estado_sesion = 'sesion_activa', api = false): EstadoAgente => ({
    id, nombre, instalado, estado_sesion, api, lee: true, escribe: !api, sandbox: !api, recibos: true, planifica: true,
  });
  const registro = [
    inventario('codex', 'Codex', true, problemas ? 'sin_sesion' : 'sesion_activa'),
    inventario('claude', 'Claude Code', true, problemas ? 'error_de_ejecucion' : 'sesion_activa'),
    inventario('antigravity', 'Antigravity'),
    inventario('gemini', 'Gemini CLI', problemas, 'no_comprobable'),
    inventario('ollama', 'Ollama', false),
    inventario('personalizado', 'Agente personalizado', false),
    inventario('deepseek', 'DeepSeek API', false, '', true),
    inventario('openrouter', 'OpenRouter', false, '', true),
  ];
  let llaves: LlaveAgente[] = [{ proveedor: 'openrouter', modo: 'api_key', estado: problemas ? 'invalida' : 'valida', ultimos: '0456' }];
  let perfil = { ejecutable: '/usr/local/bin/agente-ejemplo', argumentos: ['{prompt}'], salida: null as string | null };
  const proyectosEnsayo = proyectosEjemplo.slice(0, 2).map((proyecto, i) => ({ ...proyecto, nombre: nombresProyecto[i] }));
  const objetivos = objetivosEjemplo.slice(0, 2).map((objetivo, i) => ({
    ...objetivo, titulo: nombresProyecto[i],
    estado: i < activos ? 'en_curso' as const : 'verificado' as const,
    tareas: objetivo.tareas.map((fase, indice) => {
      const actual = indice === 2 && i < activos;
      return { ...fase, estado: actual ? 'en_curso' as const : indice > 2 && i < activos ? 'pendiente' as const : 'verificada' as const,
        agentes: [ids[i]], historial_misiones: indice === 1 ? [`anterior-${i}`] : [],
        plan_fase: fase.plan_fase && { ...fase.plan_fase, titulo: actual ? titulosFase[i] : fase.plan_fase.titulo },
        variantes: [{ agente: ids[i], manifiesto: { assignments: [{ agent: ids[i], config: { modelo: modelos[i] } }] } }],
      };
    }),
  }));
  const filaConsumo = (i: number, minutos: number): FilaConsumo => ({
    run_id: `anterior-${i}`, objetivo_id: objetivos[i].id, objetivo_titulo: nombresProyecto[i],
    fase: 'Pantalla principal', fecha: Math.floor((ahora - minutos * 60_000) / 1000), en_curso: false,
    recibos: [{ agent: ids[i], role: 'implementer', modelo: modelos[i], exit_code: 0, uso: { entrada: 9200, salida: 1700 } }],
  });

  extras.agentes_registro = () => {
    pedidos.push({ comando: 'agentes_registro' });
    return escenario === 'cargando' ? new Promise(() => {}) : registro;
  };
  extras.api_keys_listar = () => llaves;
  extras.agente_instalacion = datos => ({ ruta: `/usr/local/bin/${datos?.id}`, version: '1.8.0' });
  extras.modelos_planificador_api = () => ['DeepSeek V3.2', 'Gemini 3 Flash'];
  extras.cuentas_agente_listar = datos => [{
    id: 'predeterminada', nombre: datos?.proveedor === 'claude' ? 'Cuenta de diseño' : 'Cuenta principal',
    ruta: '/cuentas/ensayo', predeterminada: true, elegida: true, sesion_iniciada: !problemas || datos?.proveedor === 'agy', detalle: '',
  }];
  extras.cuota_cuenta = datos => {
    const proveedor = datos?.proveedor as Lectura['proveedor'];
    const lectura: Lectura = {
      proveedor, cuenta: String(datos?.cuenta), recibidoEn: ahora, motivo: null,
      datos: proveedor === 'agy' ? null : {
        primary: { usedPercent: proveedor === 'codex' ? 28 : 12, windowDurationMins: 300,
          resetsAt: Math.floor(ahora / 1000) + 45 * 60 },
        secondary: { usedPercent: proveedor === 'codex' ? 42 : 18, windowDurationMins: 10080,
          resetsAt: Math.floor(ahora / 1000) + 3 * 86400 },
      },
    };
    return lectura;
  };
  extras.cuotas_cuentas = () => [];
  extras.listar_consumo = () => ({ ilegibles: 0, filas: [filaConsumo(0, 33), filaConsumo(1, 147)] });
  extras.estado_fiber = () => ({ conectado: true });
  extras.escritorio_edicion = () => null;
  extras.escritorio_fases = () => null;
  extras['plugin:menu|new'] = datos => {
    pedidos.push({ comando: 'menu-agente', datos: datos?.options });
    return [1, 'menu-agente'];
  };
  extras['plugin:menu|popup'] = () => null;
  extras['plugin:resources|close'] = () => null;
  extras.actividad_corrida = datos => {
    const i = objetivos.findIndex(o => o.tareas[2].mision === datos?.mision);
    const inicio = ahora - (i === 0 ? 8 : 3) * 60_000;
    const lectura: RespuestaActividadCorrida = {
      pasos: [{ id: 'paso', ts: inicio, tipo: 'comando', titulo: i === 0 ? 'Pasaron las pruebas de instalación en Mac' : 'Verificó los enlaces de las fichas',
        fallo: false, en_curso: false }],
      total: 1, paso_vivo: { tipo: 'pruebas', inicio_ms: inicio, agente: ids[i], rol: 'implementador' },
      uso_en_curso: { [ids[i]]: { llamadas: 3, tokens: { entrada: 8200, salida: 1500 } } },
      ultimo_evento_ms: ahora - 20_000,
    };
    return lectura;
  };
  extras.api_key_guardar = datos => {
    const fila: LlaveAgente = { proveedor: String(datos?.proveedor), estado: 'valida', modo: 'api_key', ultimos: '6789' };
    llaves = [...llaves.filter(l => l.proveedor !== fila.proveedor), fila];
    return { fila };
  };
  extras.api_key_modo = () => null;
  extras.api_key_probar = datos => ({ fila: llaves.find(l => l.proveedor === datos?.proveedor) });
  extras.agente_personalizado_leer = () => perfil;
  extras.agente_personalizado_guardar = datos => { perfil = datos?.perfil as typeof perfil; };
  extras.cuentas_agente_iniciar_sesion = datos => { pedidos.push({ comando: 'cuentas_agente_iniciar_sesion', datos }); };
  extras.sistema_macos = () => true;
  extras.concurrencia_fases_global = () => 3;
  extras.ajuste_chat_nuevo = () => true;
  extras['plugin:notification|is_permission_granted'] = () => true;
  extras['plugin:dialog|open'] = () => '/usr/local/bin/agente-ejemplo';
  extras['plugin:opener|open_url'] = () => null;

  iniciarAccesibilidad();
  document.documentElement.dataset.theme = tema === 'light' ? 'light' : 'dark';
  authFde.usuario = { id: 'u', correo: 'prueba@quimera.local', nombre: 'Osarii', github: 'osarii', nombreGithub: 'Osarii', esFde: true } as typeof authFde.usuario;
  proyectos.lista = proyectosEnsayo;
  proyectos.cargado = true;
  tareasUI.objetivos = objetivos;
  tareasUI.cargado = true;
  for (const [i, p] of proyectosEnsayo.entries()) {
    chats.porProyecto[p.id] = { proyectoId: p.id, creadoEn: '', actualizadoEn: '',
      mensajes: [{ id: `m${i}`, rol: 'asistente', texto: '', creadoEn: '', objetivoId: objetivos[i].id }] };
  }
  usarNavegacion().irSeccion(consulta.get('vista') === 'ajustes' ? 'ajustes-agentes' : 'agentes');
</script>

<div class="app-shell"><Principal /></div>

<style>
  .app-shell { display:flex; height:100dvh; overflow:hidden; }
</style>
