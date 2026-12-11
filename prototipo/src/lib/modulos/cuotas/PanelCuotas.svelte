<script lang="ts">
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import { onMount } from 'svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import IconoIa from '$lib/ui/IconoIa.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import CuotaCuenta from './CuotaCuenta.svelte';
  import { lecturasCuotas } from './estado';
  import { nombres, type CuentaCuota } from './modelo';
  import { periodosCuota, resumirCuotas, type PeriodoCuota } from './cuotasVistaModelo';
  import { irSeccion, nav } from '$lib/estado/navegacion.svelte';
  import { conPlazo } from '$lib/util/conPlazo';
  import { servicioCuotas } from './servicio';

  let cuentas = $state<CuentaCuota[]>([]);
  let error = $state('');
  let cargando = $state(true);
  let periodo = $state<PeriodoCuota>('Sesión');
  let seleccion = $state<string | null>(null);

  const resumen = $derived(resumirCuotas(cuentas, $lecturasCuotas, periodo));
  const inventarioDisponible = $derived(cuentas.length > 0 || (!cargando && !error));
  const filaActiva = $derived(resumen.filas.find(fila => fila.id === seleccion) ?? resumen.filas[0]);
  async function listar() {
    cargando = true;
    error = '';
    try { cuentas = await conPlazo(servicioCuotas.listar(), 'La lista de cuentas tardó demasiado.'); }
    catch { error = 'No se pudieron leer las cuentas locales de Quimera.'; }
    finally { cargando = false; }
  }
  onMount(() => { void listar(); });
</script>

<section class="panel-cuotas panel-aplicacion vista-escritorio" aria-label="Cuotas por cuenta">
  <PaginaHerramienta titulo="Cuotas por cuenta" soloBarra>
    {#snippet controles()}
    <label>Ventana <select class="control-vista" bind:value={periodo}>
      {#each periodosCuota as opcion}<option value={opcion}>{opcion}</option>{/each}
    </select></label>
    <button class="control-vista" disabled={cargando} onclick={listar}><Icono nombre="girando" />{error ? 'Reintentar' : 'Actualizar cuentas'}</button>
    {/snippet}
  </PaginaHerramienta>


  <PaginaHerramienta expandir ocupado={cargando}>
    {#snippet tarjetaEstado()}
      {#if error}
        <Tarjeta><p class="estado-escritorio" role="alert">{error}{cuentas.length ? ' · Sin actualizar' : ''}</p></Tarjeta>
      {/if}
    {/snippet}
    {#snippet metricas()}
      <TarjetaMetrica etiqueta="Cuentas" valor={inventarioDisponible ? cuentas.length : null} />
      <TarjetaMetrica etiqueta="Proveedores" valor={inventarioDisponible ? resumen.proveedores : null} />
      <TarjetaMetrica etiqueta="Con lectura de {periodo.toLowerCase()}" valor={inventarioDisponible ? resumen.conDatos : null} />
    {/snippet}
    {#if cargando && !cuentas.length}
      <Tarjeta><CargaEscritorio mensaje="Leyendo cuentas…" /></Tarjeta>
    {:else if cuentas.length}
      <div class="cuentas">
        {#each resumen.filas as { cuenta, id, lectura } (id)}
          <Tarjeta>
            <div class="encabezado-cuenta">
              <IconoIa proveedor={cuenta.proveedor === 'agy' ? 'antigravity-gemini' : cuenta.proveedor} tamano={17} />
              <div><h3>{cuenta.nombre}</h3><p>{nombres[cuenta.proveedor]}{lectura?.datos?.planType ? ` · ${lectura.datos.planType}` : ''}</p></div>
              <button class="control-vista" aria-pressed={filaActiva?.id === id}
                onclick={() => seleccion = id}>Seleccionar cuenta</button>
            </div>
            <CuotaCuenta proveedor={cuenta.proveedor} cuenta={cuenta.id} autoConsultar={filaActiva?.id === id} ventanaDestacada={periodo} />
          </Tarjeta>
        {/each}
      </div>
    {:else if !error}
      <Tarjeta><EstadoVacio titulo="Sin cuentas disponibles" icono="usuario" detalle="Configura una cuenta de agente para consultar su cuota.">
        {#if nav.seccion !== 'llaves'}<button class="control-vista" onclick={() => irSeccion('llaves')}>Abrir Cuentas</button>{/if}
      </EstadoVacio></Tarjeta>
    {/if}
    <ComoFunciona>
        <p>Los perfiles pueden compartir suscripción. La píldora de IA muestra la sesión de la última cuenta consultada por proveedor.</p>
        <p>Codex se consulta a pedido, con un mínimo de cinco minutos entre consultas por perfil. Puede contactar a OpenAI.</p>
        <p>Claude suma tokens del historial local de cada perfil en las últimas cinco horas y los últimos siete días. El historial local no informa el límite de la suscripción.</p>
        <p>«Recibido» es la hora local de recepción. La lectura se conserva durante esta sesión. La fuente de Codex es el app-server del perfil indicado.</p>
    </ComoFunciona>
  </PaginaHerramienta>
</section>

<style>
  section { background:var(--panel); }
  label { display:flex; align-items:center; gap:6px; color:var(--txt2); }
  select { background:var(--campo); color:var(--txt); }
  h3,p { margin:0; overflow-wrap:anywhere; }
  p { color:var(--txt2); line-height:1.5; }
  .cuentas { display:grid; gap:14px; grid-template-columns:repeat(auto-fit,minmax(min(100%, 390px),1fr)); align-items:start; }
  .encabezado-cuenta { display:flex; align-items:center; flex-wrap:wrap; gap:8px; }
  .encabezado-cuenta > div { flex:1; min-width:0; }
  button[aria-pressed="true"] { border-color:var(--acento-texto); }
</style>
