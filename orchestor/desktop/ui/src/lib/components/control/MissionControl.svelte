<script>
import Objetivos from './Objetivos.svelte';
import Manifiesto from './Manifiesto.svelte';
import Detalle from './Detalle.svelte';
import Misiones from './Misiones.svelte';
import Inicio from './Inicio.svelte';
  import { onMount } from 'svelte';

  import {
    filtrarMisiones,
    formatearDuracion,
    formatearEstadoPc,
    formatearEstadoServicio,
    formatearMotivoVeredicto,
    formatearNumero,
    formatearVeredicto,
    MANIFIESTOS_EJEMPLO,
    validarManifiestoCliente,
  } from '../../mission-control.js';
  import {
    cancelarMision,
    configurarPuenteCastor,
    crearMision,
    crearProyectoTickets,
    detalleMision,
    estadoServicios,
    guardarConfiguracionOllama,
    guardarConfiguracionCastor,
    guardarTokenCastor,
    listarMisiones,
    listarProyectos,
    obtenerConfiguracion,
    probarConexionOllama,
    probarConexionCastor,
    validarManifiesto,
  } from '../../tauri-client.js';

  let vista = $state('inicio');

  // Estado de servicios (Inicio)
  let servicios = $state(null);
  let cargandoEstado = $state(true);
  let errorEstado = $state('');
  let cambiandoPuente = $state(false);

  // Configuración de servidor de modelos (Ollama)
  let urlOllamaInput = $state('');
  let origenOllama = $state('');
  let archivoRutaOllama = $state('');
  let avisoOllamaEntorno = $state(false);
  let probandoOllama = $state(false);
  let guardandoOllama = $state(false);
  let resultadoPruebaOllama = $state(null);
  let mensajeGuardadoOllama = $state('');
  let errorGuardadoOllama = $state('');
  let errorCargaConfiguracion = $state('');

  let urlCastorInput = $state('');
  let origenCastor = $state('');
  let tokenCastorInput = $state('');
  let origenTokenCastor = $state('');
  let tokenCastorConfigurado = $state(false);
  let mostrarTokenCastor = $state(false);
  let probandoCastor = $state(false);
  let guardandoCastor = $state(false);
  let resultadoPruebaCastor = $state(null);
  let mensajeGuardadoCastor = $state('');
  let errorGuardadoCastor = $state('');

  // Proyectos y misiones
  let proyectos = $state([]);
  let misiones = $state([]);
  let cargandoLista = $state(true);
  let errorLista = $state('');
  let filtroProyecto = $state('');
  let filtroEstado = $state('TODOS');
  let busquedaMision = $state('');

  // Detalle de misión
  let misionActual = $state(null);
  let cargandoDetalle = $state(false);
  let errorDetalle = $state('');
  let cancelandoMision = $state(false);

  // Nueva misión S0
  let textoManifiesto = $state(MANIFIESTOS_EJEMPLO[0].json);
  let resultadoValidacion = $state(null);
  let validandoManifiesto = $state(false);
  let creandoMision = $state(false);
  let errorNuevaMision = $state('');

  const misionesFiltradas = $derived(
    filtrarMisiones(misiones, {
      proyectoId: filtroProyecto,
      filtroEstado,
      busqueda: busquedaMision,
    })
  );

  const infoMotor = $derived(formatearEstadoServicio(servicios?.motor?.estado));
  const infoCastor = $derived(formatearEstadoServicio(servicios?.castor?.estado));
  const infoPc = $derived(formatearEstadoPc(servicios?.pc));

  async function cargarEstadoServicios() {
    cargandoEstado = true;
    errorEstado = '';
    try {
      servicios = await estadoServicios();
    } catch (err) {
      errorEstado = err?.message ?? 'No se pudo consultar el estado de los servicios.';
    } finally {
      cargandoEstado = false;
    }
  }

  async function cargarProyectosYMisiones() {
    cargandoLista = true;
    errorLista = '';
    try {
      const [proys, mis] = await Promise.all([listarProyectos(), listarMisiones(null)]);
      proyectos = Array.isArray(proys) ? proys : [];
      misiones = Array.isArray(mis) ? mis : [];
      if (!misionActual && misiones.length > 0) {
        await cargarDetalle(misiones[0].id, false);
      }
    } catch (err) {
      errorLista = err?.message ?? 'No se pudieron cargar los proyectos y misiones.';
    } finally {
      cargandoLista = false;
    }
  }

  async function cargarDetalle(id, cambiarVista = true) {
    if (!id) return;
    if (cambiarVista) {
      vista = 'detalle';
    }
    cargandoDetalle = true;
    errorDetalle = '';
    try {
      misionActual = await detalleMision(id);
    } catch (err) {
      errorDetalle = err?.message ?? `No se pudo cargar la misión ${id}.`;
    } finally {
      cargandoDetalle = false;
    }
  }

  async function alternarPuenteCastor() {
    if (!servicios?.motor || cambiandoPuente) return;
    cambiandoPuente = true;
    errorEstado = '';
    try {
      servicios = await configurarPuenteCastor(!servicios.motor.puente_castor);
    } catch (err) {
      errorEstado = err?.message ?? 'No se pudo actualizar la configuración del puente con Castor.';
    } finally {
      cambiandoPuente = false;
    }
  }

  async function ejecutarValidacionManifiesto() {
    validandoManifiesto = true;
    errorNuevaMision = '';
    try {
      const local = validarManifiestoCliente(textoManifiesto);
      if (!local.valido) {
        resultadoValidacion = local;
        return;
      }
      resultadoValidacion = await validarManifiesto(textoManifiesto);
    } catch (err) {
      errorNuevaMision = err?.message ?? 'Error al validar el manifiesto S0.';
    } finally {
      validandoManifiesto = false;
    }
  }

  async function ejecutarCrearMision() {
    creandoMision = true;
    errorNuevaMision = '';
    try {
      const local = validarManifiestoCliente(textoManifiesto);
      if (!local.valido) {
        resultadoValidacion = local;
        errorNuevaMision = 'Corrige los errores del manifiesto S0 antes de crear la misión.';
        return;
      }
      const creada = await crearMision(textoManifiesto);
      misionActual = creada;
      await Promise.all([cargarProyectosYMisiones(), cargarEstadoServicios()]);
      vista = 'detalle';
    } catch (err) {
      errorNuevaMision = err?.message ?? 'No se pudo crear la misión.';
    } finally {
      creandoMision = false;
    }
  }

  async function crearProyectoEjemplo() {
    errorNuevaMision = '';
    try {
      textoManifiesto = await crearProyectoTickets();
      resultadoValidacion = validarManifiestoCliente(textoManifiesto);
    } catch (err) {
      errorNuevaMision = err?.message ?? 'No se pudo crear el proyecto de ejemplo.';
    }
  }

  async function ejecutarCancelarMision() {
    if (!misionActual?.resumen?.id || cancelandoMision) return;
    cancelandoMision = true;
    errorDetalle = '';
    try {
      misionActual = await cancelarMision(misionActual.resumen.id);
      await cargarProyectosYMisiones();
    } catch (err) {
      errorDetalle = err?.message ?? 'No se pudo cancelar la misión.';
    } finally {
      cancelandoMision = false;
    }
  }

  function elegirEjemploManifiesto(ejemplo) {
    textoManifiesto = ejemplo.json;
    resultadoValidacion = validarManifiestoCliente(ejemplo.json);
    errorNuevaMision = '';
  }

  function cargarArchivoManifiesto(evento) {
    const archivo = evento.currentTarget?.files?.[0];
    if (!archivo) return;
    const lector = new FileReader();
    lector.onload = () => {
      textoManifiesto = String(lector.result ?? '');
      resultadoValidacion = validarManifiestoCliente(textoManifiesto);
      errorNuevaMision = '';
    };
    lector.onerror = () => {
      errorNuevaMision = 'No se pudo leer el archivo seleccionado.';
    };
    lector.readAsText(archivo);
  }

  async function cargarConfiguracionOllama() {
    errorCargaConfiguracion = '';
    try {
      const cfg = await obtenerConfiguracion();
      if (cfg) {
        urlOllamaInput = cfg.ollama_url || '';
        urlCastorInput = cfg.castor_url || '';
        origenCastor = cfg.origen_castor || 'por_defecto';
        origenTokenCastor = cfg.origen_castor_token || 'por_defecto';
        tokenCastorConfigurado = Boolean(cfg.castor_token_configurado);
        origenOllama = cfg.origen || 'por_defecto';
        archivoRutaOllama = cfg.archivo_ruta || '';
        avisoOllamaEntorno = cfg.origen === 'entorno';
      }
    } catch (err) {
      errorCargaConfiguracion = err?.message || 'No se pudo cargar la configuración guardada.';
    }
  }

  async function ejecutarProbarConexionOllama() {
    const url = urlOllamaInput.trim();
    if (!url) return;
    probandoOllama = true;
    resultadoPruebaOllama = null;
    mensajeGuardadoOllama = '';
    errorGuardadoOllama = '';
    try {
      const res = await probarConexionOllama(url);
      resultadoPruebaOllama = res;
    } catch (err) {
      resultadoPruebaOllama = {
        disponible: false,
        url,
        latencia_ms: null,
        error: err.message || 'Error al probar conexión.',
        version: null,
      };
    } finally {
      probandoOllama = false;
    }
  }

  async function ejecutarGuardarOllama() {
    const url = urlOllamaInput.trim();
    if (!url) return;
    guardandoOllama = true;
    mensajeGuardadoOllama = '';
    errorGuardadoOllama = '';
    try {
      const cfg = await guardarConfiguracionOllama(url);
      urlOllamaInput = cfg.ollama_url || url;
      origenOllama = cfg.origen;
      archivoRutaOllama = cfg.archivo_ruta || '';
      avisoOllamaEntorno = cfg.origen === 'entorno';
      mensajeGuardadoOllama =
        cfg.origen === 'entorno'
          ? 'Guardado en el archivo de configuración (la variable de entorno OLLAMA_URL sigue teniendo prioridad).'
          : 'Configuración guardada correctamente.';
      await cargarEstadoServicios();
    } catch (err) {
      errorGuardadoOllama = err.message || 'Error al guardar la configuración.';
    } finally {
      guardandoOllama = false;
    }
  }

  async function ejecutarProbarConexionCastor() {
    probandoCastor = true;
    resultadoPruebaCastor = null;
    try {
      resultadoPruebaCastor = await probarConexionCastor(urlCastorInput.trim(), tokenCastorInput);
    } catch (err) {
      resultadoPruebaCastor = { disponible: false, error: err.message };
    } finally {
      probandoCastor = false;
    }
  }

  async function ejecutarGuardarCastor() {
    guardandoCastor = true;
    errorGuardadoCastor = '';
    mensajeGuardadoCastor = '';
    try {
      const cfg = await guardarConfiguracionCastor(urlCastorInput.trim());
      if (tokenCastorInput) {
        const tokenCfg = await guardarTokenCastor(tokenCastorInput);
        origenTokenCastor = tokenCfg.origen_castor_token;
        tokenCastorConfigurado = tokenCfg.castor_token_configurado;
        tokenCastorInput = '';
      }
      urlCastorInput = cfg.castor_url;
      origenCastor = cfg.origen_castor;
      mensajeGuardadoCastor = origenCastor === 'entorno'
        ? 'Guardado en el archivo; la variable de entorno sigue teniendo prioridad.'
        : 'Configuración guardada correctamente.';
      await cargarEstadoServicios();
    } catch (err) {
      errorGuardadoCastor = err.message || 'Error al guardar la configuración.';
    } finally {
      guardandoCastor = false;
    }
  }

  onMount(() => {
    cargarEstadoServicios();
    cargarProyectosYMisiones();
    cargarConfiguracionOllama();
  });

const model = { crearProyectoEjemplo, get vista() { return vista; }, set vista(v) { vista = v; }, get servicios() { return servicios; }, set servicios(v) { servicios = v; }, get cargandoEstado() { return cargandoEstado; }, set cargandoEstado(v) { cargandoEstado = v; }, get errorEstado() { return errorEstado; }, set errorEstado(v) { errorEstado = v; }, get cambiandoPuente() { return cambiandoPuente; }, set cambiandoPuente(v) { cambiandoPuente = v; }, get urlCastorInput() { return urlCastorInput; }, set urlCastorInput(v) { urlCastorInput = v; }, get origenCastor() { return origenCastor; }, get tokenCastorInput() { return tokenCastorInput; }, set tokenCastorInput(v) { tokenCastorInput = v; }, get origenTokenCastor() { return origenTokenCastor; }, get tokenCastorConfigurado() { return tokenCastorConfigurado; }, get mostrarTokenCastor() { return mostrarTokenCastor; }, set mostrarTokenCastor(v) { mostrarTokenCastor = v; }, get probandoCastor() { return probandoCastor; }, get guardandoCastor() { return guardandoCastor; }, get resultadoPruebaCastor() { return resultadoPruebaCastor; }, get mensajeGuardadoCastor() { return mensajeGuardadoCastor; }, get errorGuardadoCastor() { return errorGuardadoCastor; }, ejecutarProbarConexionCastor, ejecutarGuardarCastor, get urlOllamaInput() { return urlOllamaInput; }, set urlOllamaInput(v) { urlOllamaInput = v; }, get origenOllama() { return origenOllama; }, get archivoRutaOllama() { return archivoRutaOllama; }, get avisoOllamaEntorno() { return avisoOllamaEntorno; }, get probandoOllama() { return probandoOllama; }, get guardandoOllama() { return guardandoOllama; }, get resultadoPruebaOllama() { return resultadoPruebaOllama; }, get mensajeGuardadoOllama() { return mensajeGuardadoOllama; }, get errorGuardadoOllama() { return errorGuardadoOllama; }, get errorCargaConfiguracion() { return errorCargaConfiguracion; }, get proyectos() { return proyectos; }, set proyectos(v) { proyectos = v; }, get misiones() { return misiones; }, set misiones(v) { misiones = v; }, get cargandoLista() { return cargandoLista; }, set cargandoLista(v) { cargandoLista = v; }, get errorLista() { return errorLista; }, set errorLista(v) { errorLista = v; }, get filtroProyecto() { return filtroProyecto; }, set filtroProyecto(v) { filtroProyecto = v; }, get filtroEstado() { return filtroEstado; }, set filtroEstado(v) { filtroEstado = v; }, get busquedaMision() { return busquedaMision; }, set busquedaMision(v) { busquedaMision = v; }, get misionActual() { return misionActual; }, set misionActual(v) { misionActual = v; }, get cargandoDetalle() { return cargandoDetalle; }, set cargandoDetalle(v) { cargandoDetalle = v; }, get errorDetalle() { return errorDetalle; }, set errorDetalle(v) { errorDetalle = v; }, get cancelandoMision() { return cancelandoMision; }, set cancelandoMision(v) { cancelandoMision = v; }, get textoManifiesto() { return textoManifiesto; }, set textoManifiesto(v) { textoManifiesto = v; }, get resultadoValidacion() { return resultadoValidacion; }, set resultadoValidacion(v) { resultadoValidacion = v; }, get validandoManifiesto() { return validandoManifiesto; }, set validandoManifiesto(v) { validandoManifiesto = v; }, get creandoMision() { return creandoMision; }, set creandoMision(v) { creandoMision = v; }, get errorNuevaMision() { return errorNuevaMision; }, set errorNuevaMision(v) { errorNuevaMision = v; }, get misionesFiltradas() { return misionesFiltradas; }, get infoMotor() { return infoMotor; }, get infoCastor() { return infoCastor; }, get infoPc() { return infoPc; }, cargarEstadoServicios, cargarProyectosYMisiones, cargarConfiguracionOllama, ejecutarProbarConexionOllama, ejecutarGuardarOllama, cargarDetalle, alternarPuenteCastor, ejecutarValidacionManifiesto, ejecutarCrearMision, ejecutarCancelarMision, elegirEjemploManifiesto, cargarArchivoManifiesto, filtrarMisiones, formatearDuracion, formatearEstadoPc, formatearEstadoServicio, formatearMotivoVeredicto, formatearNumero, formatearVeredicto, MANIFIESTOS_EJEMPLO, validarManifiestoCliente };
</script>
<header class="control-header"><div><h1>Avanzado</h1><p>Servicios, misiones y evidencia del sistema.</p></div></header>
<nav class="control-tabs" aria-label="Secciones de Avanzado">
{#each [['inicio','Servicios'],['misiones','Proyectos y misiones'],['detalle','Evidencia'],['nueva','Manifiesto S0'],['objetivos','Trabajo persistente']] as [id,label] (id)}
<button class:chosen={vista === id} onclick={() => vista=id}>{label}</button>
{/each}
<button onclick={() => { cargarEstadoServicios(); cargarProyectosYMisiones(); }}>Actualizar</button>
</nav>
<div class="control-content">
{#if vista === 'inicio'}<Inicio {model} />{:else if vista === 'misiones'}<Misiones {model} />{:else if vista === 'detalle'}<Detalle {model} />{:else if vista === 'objetivos'}<Objetivos />{:else}<Manifiesto {model} />{/if}
</div>
