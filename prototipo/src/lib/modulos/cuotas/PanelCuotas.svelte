<script lang="ts">
  import { numeroCR } from '$lib/shell/navegacionModelo';
  import { plegable } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import BarraUso from '$lib/ui/BarraUso.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import IconoIa from '$lib/ui/IconoIa.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { alternarMovimiento, duraciones } from '$lib/ui/movimiento';
  import CuotaCuenta from './CuotaCuenta.svelte';
  import { lecturasCuotas } from './estado';
  import { nombres, type CuentaCuota } from './modelo';
  import { periodosCuota, resumirCuotas, type PeriodoCuota } from './cuotasVistaModelo';
  import { irSeccion } from '$lib/estado/navegacion.svelte';
  import { servicioCuotas } from './servicio';

  let cuentas = $state<CuentaCuota[]>([]);
  let error = $state('');
  let cargando = $state(true);
  let periodo = $state<PeriodoCuota>('Sesión');
  let seleccion = $state<string | null>(null);
  let teclado = $state(false);
  const valores = new Map<string, number>();
  const resumen = $derived(resumirCuotas(cuentas, $lecturasCuotas, periodo));
  const filaActiva = $derived(resumen.filas.find(fila => fila.id === seleccion) ?? resumen.filas[0]);
  const inspector = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => !teclado };
  async function listar() {
    cargando = true;
    error = '';
    try { cuentas = await servicioCuotas.listar(); }
    catch { error = 'No se pudieron leer las cuentas locales de Quimera.'; }
    finally { cargando = false; }
  }
  onMount(() => { void listar(); });
</script>

<section class="panel-cuotas panel-aplicacion vista-escritorio" aria-label="Cuotas por cuenta">
  <BarraHerramientas titulo="Cuotas por cuenta" subtitulo={cargando ? undefined : `Cuotas de ${numeroCR.format(cuentas.length)} cuentas`}>
    <label>Ventana <select class="control-vista" bind:value={periodo}>
      {#each periodosCuota as opcion}<option value={opcion}>{opcion}</option>{/each}
    </select></label>
    <button class="control-vista" disabled={cargando} onclick={listar}><Icono nombre="girando" />{error ? 'Reintentar' : 'Actualizar cuentas'}</button>
  </BarraHerramientas>


  {#if cuentas.length || (!cargando && !error)}
    <dl class="resumen-escritorio">
      <div><dt>Cuentas</dt><dd>{numeroCR.format(cuentas.length)}</dd></div>
      <div><dt>Proveedores</dt><dd>{numeroCR.format(resumen.proveedores)}</dd></div>
      <div><dt>Con lectura de {periodo.toLowerCase()}</dt><dd>{numeroCR.format(resumen.conDatos)} de {numeroCR.format(cuentas.length)}</dd></div>
    </dl>
  {/if}
  {#if error}<p class="estado-escritorio" role="alert">{error}{cuentas.length ? ' · Sin actualizar' : ''}</p>{/if}
  <div class="division-escritorio" data-momento-contenido>
    <aside class="lateral-escritorio" aria-label="Cuentas locales" use:navegarFilas>
      <h3 class="titulo-lista-escritorio">Cuentas locales</h3>
      {#if cargando && !cuentas.length}<CargaEscritorio mensaje="Leyendo cuentas…" />{/if}
      {#each resumen.filas as { cuenta, id, ventana } (id)}
        <button class="fila-escritorio cuenta" type="button" data-fila aria-current={filaActiva?.id === id ? 'true' : undefined} onclick={(e) => { teclado = e.detail === 0; seleccion = id; }}>
          <IconoIa proveedor={cuenta.proveedor === 'agy' ? 'antigravity-gemini' : cuenta.proveedor} tamano={17} />
          <span class="fila-principal">
            <strong>{cuenta.nombre}</strong>
            <small>{nombres[cuenta.proveedor]} · {ventana.tokensLocales !== null ? `${numeroCR.format(ventana.tokensLocales)} tokens locales` : ventana.usado === null ? ventana.motivo : `${numeroCR.format(Math.round(ventana.usado))} % usado`}</small>
          </span>
        </button>
        {#if ventana.usado !== null}
          <div class="uso-fila"><BarraUso etiqueta={`${cuenta.nombre}, ${periodo}: porcentaje usado`} valor={ventana.usado} id={`${id}:${periodo}`} {valores} /></div>
        {/if}
      {/each}
    </aside>
    <div class="inspector-escritorio">
      {#if filaActiva}
        {@const { cuenta, lectura } = filaActiva}
        {#key filaActiva.id}
          <article in:alternarMovimiento={inspector}>
            <h3>{cuenta.nombre}</h3>
            <p>{nombres[cuenta.proveedor]} · {cuenta.id}{lectura?.datos?.planType ? ` · ${lectura.datos.planType}` : ''}</p>
            <CuotaCuenta proveedor={cuenta.proveedor} cuenta={cuenta.id} />
          </article>
        {/key}
      {:else if !cargando && !error}
        <p class="estado-escritorio" role="status">Sin cuentas disponibles. Configura una cuenta de agente en Ajustes.</p>
        <button class="control-vista" onclick={() => irSeccion('ajustes')}>Abrir Ajustes</button>
      {/if}
      <details use:plegable>
        <summary>Cómo se leen las cuotas</summary>
        <p>Los perfiles pueden compartir suscripción. La píldora de IA muestra la sesión de la última cuenta consultada por proveedor.</p>
        <p>Codex se consulta a pedido, con un mínimo de cinco minutos entre consultas por perfil. Puede contactar a OpenAI.</p>
        <p>Claude suma tokens del historial local de cada perfil en las últimas cinco horas y los últimos siete días. El historial local no informa el límite de la suscripción.</p>
        <p>«Recibido» es la hora local de recepción. La lectura se conserva durante esta sesión. La fuente de Codex es el app-server del perfil indicado.</p>
      </details>
    </div>
  </div>
</section>

<style>
  section { background:var(--panel); }
  label { display:flex; align-items:center; gap:6px; color:var(--txt2); }
  select { background:var(--campo); color:var(--txt); }
  h3,p { margin:0; overflow-wrap:anywhere; }
  p { color:var(--txt2); line-height:1.5; }
  .cuenta small { display:block; margin-top:3px; }
  .uso-fila { padding:3px 8px 8px 32px; }
  article { display:grid; gap:8px; }
  details { margin-top:14px; border-top:1px solid var(--linea); color:var(--txt2); }
  summary { cursor:pointer; padding:8px 0; }
  details p + p { margin-top:6px; }
</style>
