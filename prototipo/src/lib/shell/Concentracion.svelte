<script module lang="ts">
  import { prepararSesion, type SesionRegistrada } from './concentracionModelo';
  const clave = 'quimera:concentracion:sesiones-v1';
  let sesion = $state(prepararSesion(20));
  let porGuardar: SesionRegistrada[] = [];
</script>

<script lang="ts">
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import { minutosDeConcentracion } from './concentracionPaginaModelo';
  import { onMount } from 'svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import Confirmacion, { marcarConfirmacion, type MarcaConfirmacion } from '$lib/ui/Confirmacion.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import GrupoFilas from '$lib/ui/GrupoFilas.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import {
    actualizarSesion, duracionesSesion, iniciarSesion, leerHistorialConcentracion,
    relojSesion, type MinutosSesion,
  } from './concentracionModelo';

  let historial = $state.raw<SesionRegistrada[]>([]);
  let cargando = $state(true);
  let errorLectura = $state(false);
  let errorGuardado = $state(false);
  let marca = $state.raw<MarcaConfirmacion>();
  const fecha = new Intl.DateTimeFormat('es-CR', { dateStyle: 'medium', timeStyle: 'short' });
  const textos = { lista: 'Lista para iniciar', activa: 'Sesión en curso', pausada: 'En pausa', terminada: 'Sesión completada' };
  const acciones = { lista: 'Iniciar', activa: 'Pausar', pausada: 'Reanudar', terminada: 'Iniciar otra sesión' };

  onMount(() => {
    cargarHistorial();
    actualizar();
  });
  sondearVisible(() => actualizar(), 1000, () => sesion.estado === 'activa');

  function guardarHistorial() {
    if (errorLectura || !porGuardar.length) return;
    try {
      localStorage.setItem(clave, JSON.stringify(historial));
      porGuardar = [];
      errorGuardado = false;
    } catch { errorGuardado = true; }
  }

  function cargarHistorial() {
    try {
      historial = [...porGuardar, ...leerHistorialConcentracion(localStorage.getItem(clave) ?? '[]')];
      errorLectura = false;
      guardarHistorial();
    } catch { errorLectura = true; historial = [...porGuardar]; }
    finally { cargando = false; }
  }

  function actualizar(pausar = false) {
    const resultado = actualizarSesion(sesion, Date.now(), pausar);
    sesion = resultado.sesion;
    if (resultado.registro) {
      marca = marcarConfirmacion();
      porGuardar.unshift(resultado.registro);
      historial = [resultado.registro, ...historial];
      guardarHistorial();
    }
  }

  function alternar() {
    if (sesion.estado === 'activa') actualizar(true);
    else sesion = iniciarSesion(sesion, Date.now());
  }
</script>

<section class="panel-aplicacion vista-escritorio" aria-label="Concentración">
  <PaginaHerramienta titulo="Concentración" soloBarra>
    {#snippet controles()}
    <label class="duracion">Duración <select class="control-vista" disabled={sesion.estado === 'activa'} value={sesion.minutos}
      onchange={e => sesion = prepararSesion(Number(e.currentTarget.value) as MinutosSesion)}>
      {#each duracionesSesion as duracion (duracion)}<option value={duracion}>{duracion} min</option>{/each}
    </select></label>
    <button class="control-vista" disabled={sesion.estado === 'lista'} onclick={() => { actualizar(); sesion = prepararSesion(sesion.minutos); }}>Reiniciar</button>
    <button class="control-vista primaria-vista" use:relleno onclick={alternar}><EtiquetaRodante>{acciones[sesion.estado]}</EtiquetaRodante></button>
    {/snippet}
  </PaginaHerramienta>


  <PaginaHerramienta expandir ocupado={cargando}>
    {#snippet metricas()}
      <TarjetaMetrica etiqueta="Duración elegida" valor={sesion.minutos + ' min'} />
      <TarjetaMetrica etiqueta="Sesiones completadas" valor={cargando || errorLectura ? null : historial.length} />
      <TarjetaMetrica etiqueta="Tiempo completado" valor={cargando || errorLectura ? null : minutosDeConcentracion(historial) + ' min'} />
    {/snippet}
  <div class="reloj-division">
    <Tarjeta>
    <div class="inspector-escritorio reloj">
      <div class="indicador" class:activa={sesion.estado === 'activa'}>
        <div class="tiempo" role="timer" aria-label="Tiempo restante">{relojSesion(sesion.restante)}</div>
        <p role="status">{#if sesion.estado === 'terminada' && marca}<Confirmacion {marca} />{:else}<Icono nombre={sesion.estado === 'terminada' ? 'hecho' : 'reloj'} />{/if}{textos[sesion.estado]}</p>
      </div>
    </div>
    </Tarjeta>
    <Tarjeta titulo="Historial local">
      {#if cargando}<CargaEscritorio mensaje="Cargando sesiones…" />{/if}
      {#if errorLectura || errorGuardado}
        <EstadoVacio tipo="error" titulo={errorLectura ? 'No se pudo leer el historial local' : 'Hay sesiones pendientes de guardar'}>
          <button class="control-vista" onclick={errorLectura ? cargarHistorial : guardarHistorial}>Reintentar</button>
        </EstadoVacio>
      {/if}
      {#if !cargando && !errorLectura && historial.length}
        <GrupoFilas titulo="Sesiones completadas" cantidad={historial.length}>
          <ul>
            {#each historial as registro}
              <li><time datetime={new Date(registro.fin).toISOString()}>{fecha.format(registro.fin)}</time><span>{registro.minutos} min</span></li>
            {/each}
          </ul>
        </GrupoFilas>
      {:else if !cargando && !errorLectura && !errorGuardado}
        <EstadoVacio icono="reloj" titulo="Todavía no hay sesiones completadas">
          <button class="control-vista" disabled={sesion.estado === 'activa'} onclick={alternar}>{acciones[sesion.estado]}</button>
        </EstadoVacio>
      {/if}
    </Tarjeta>
  </div>
  <ComoFunciona><p>El reloj sigue activo al cambiar de sección. Las sesiones completadas se guardan en este equipo.</p></ComoFunciona>
  </PaginaHerramienta>
</section>

<style>
  .duracion { display:flex; align-items:center; gap:6px; color:var(--txt2); }
  .reloj-division { display:grid; gap:14px; align-items:start; grid-template-columns:minmax(0,1.1fr) minmax(165px,.8fr); }
  .reloj { display:grid; align-items:center; justify-items:center; }
  .indicador { display:grid; justify-items:center; gap:8px; padding:10px; }
  .tiempo { font:600 clamp(2rem,10cqi,5rem)/1 var(--mono); font-variant-numeric:tabular-nums; letter-spacing:-.05em; }
  .activa .tiempo { color:var(--txt2); }
  p { margin:0; display:flex; gap:6px; align-items:center; color:var(--txt2); }
  ul { list-style:none; margin:0; padding:0; }
  li { display:flex; justify-content:space-between; gap:6px; padding:8px; font-size:var(--f-sec); border-bottom:1px solid var(--linea); }
  li span { white-space:nowrap; font-variant-numeric:tabular-nums; }
  @container aplicacion (max-width:430px) {
    .reloj-division { grid-template-columns:minmax(0,1fr); grid-template-rows:minmax(5rem,1fr) minmax(0,1fr); }
  }
</style>
