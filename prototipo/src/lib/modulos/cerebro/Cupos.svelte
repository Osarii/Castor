<script lang="ts">
  import type { Snippet } from 'svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import { onMount } from 'svelte';
  import { nombres, ventanas } from '../cuotas/modelo';
  import { estadoBloqueo } from './cupos';
  import { ControlCupos } from './controlCupos.svelte';
  import TarjetaEstado from '$lib/ui/pagina/TarjetaEstado.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Gasto from './Gasto.svelte';
  import { importeUSD } from './gasto';
  import { cuentasPorProveedor } from './herramientasModelo';
  const proveedores = ['codex', 'claude', 'agy'] as const;
  let { vista = 'cupos', controles }: { vista?: 'cupos' | 'gasto'; controles?: Snippet } = $props();
  const esGasto = $derived(vista === 'gasto');
  const c = new ControlCupos(() => vista);
  onMount(() => { void c.ejecutar(() => c.actualizar()); return () => { c.montado = false; }; });
  $effect(() => {
    if (vista === 'cupos' && c.estado && !c.cuentasCargadas && !c.ocupado) void c.ejecutar(() => c.cargarCuentas());
  });
</script>

<PaginaHerramienta titulo={esGasto ? 'Presupuesto' : 'Cupos y modelos'}
  descripcion={esGasto ? 'Configura las reservas estimadas de las misiones de Claude.' : 'Configura las reglas de las misiones y consulta la disponibilidad por cuenta.'}
  controles={esGasto ? undefined : controles} ocupado={c.ocupado}>
  {#snippet principal()}
    <button class="b primaria-vista" use:relleno type="submit" form="reglas-misiones" disabled={c.ocupado || !c.estado}>
      <EtiquetaRodante>{esGasto ? 'Guardar presupuesto' : 'Guardar reglas'}</EtiquetaRodante>
    </button>
  {/snippet}
  {#snippet secundarias()}
    <button class="b control-vista" data-cierra-popover disabled={c.ocupado} onclick={() => c.ejecutar(() => c.actualizar())}>Actualizar estado</button>
  {/snippet}
  {#snippet tarjetaEstado()}
    {#if esGasto && c.estado}
      <TarjetaEstado nombre="Límite de presupuesto estimado" activo={c.usarGasto} deshabilitado={c.ocupado}
        detalle={c.usarGasto ? 'Claude reserva un importe antes de cada invocación.' : 'Las próximas misiones quedan sin este límite si guardas el ajuste.'}
        alternar={() => c.usarGasto = !c.usarGasto} />
    {/if}
  {/snippet}
  {#snippet metricas()}
    {#if esGasto}
      {@const gasto = c.estado?.config.gasto}
      <TarjetaMetrica etiqueta="Reservado hoy" valor={c.estado && importeUSD(c.estado.reservado_centavos)} detalle="Asignación local" />
      <TarjetaMetrica etiqueta="Límite diario guardado" valor={gasto && importeUSD(gasto.diario_centavos)} />
      <TarjetaMetrica etiqueta="Máximo por invocación" valor={gasto && importeUSD(gasto.invocacion_centavos)} />
    {:else}
      {#each proveedores as proveedor (proveedor)}
        {@const resumen = c.estado && cuentasPorProveedor(proveedor, c.cuentas, c.estado)}
        <TarjetaMetrica etiqueta={`Llamadas registradas · ${nombres[proveedor]}`}
          valor={c.consumo && (c.consumo.find(grupo => grupo.clave === proveedor)?.recibos.length ?? 0)}
          detalle={c.cuentasLeidas && resumen ? `${resumen.cuentas.toLocaleString('es-CR')} cuentas · ${resumen.bloqueos.toLocaleString('es-CR')} bloqueos registrados` : undefined} />
      {/each}
      <TarjetaMetrica etiqueta="Invocaciones reservadas hoy" valor={c.estado?.invocaciones} detalle={c.estado?.config.diario ? `Límite guardado · ${c.estado.config.diario.toLocaleString('es-CR')}` : undefined} />
    {/if}
  {/snippet}
  {#if c.error}
    <Tarjeta><EstadoVacio tipo="error" titulo="No se pudo completar la operación" detalle={c.error}>
      <button class="b control-vista" disabled={c.ocupado} onclick={() => c.ejecutar(() => c.actualizar())}>Actualizar estado</button>
    </EstadoVacio></Tarjeta>
  {:else if !c.estado}
    <Tarjeta><EstadoVacio tipo="cargando" titulo={esGasto ? 'Cargando presupuesto…' : 'Cargando cupos…'} /></Tarjeta>
  {/if}
  {#if c.mensaje}<Tarjeta><p role="status">{c.mensaje}</p></Tarjeta>{/if}
  {#if c.estado}
    <div class="columnas">
      <Tarjeta titulo={esGasto ? 'Configuración del límite' : 'Reglas de invocación'}>
        <form id="reglas-misiones" onsubmit={e => { e.preventDefault(); void c.ejecutar(() => c.guardar()); }}>
          <fieldset disabled={c.ocupado} aria-label={esGasto ? 'Presupuesto estimado' : 'Reglas de las próximas invocaciones'}>
            {#if esGasto}
              {#if c.usarGasto}
                <Gasto bind:diario={c.diarioGasto} bind:invocacion={c.invocacionGasto} bind:aceptado={c.aceptadoGasto} />
              {:else}
                <p>Activa el límite para editar los importes de Claude.</p>
              {/if}
            {:else}
              <label class="opcion"><input type="checkbox" role="switch" bind:checked={c.recordar} />Recordar cuentas sin cuota y esperar su reinicio</label>
              <label class="opcion"><input type="checkbox" role="switch" bind:checked={c.usarTope} />Limitar invocaciones por día</label>
              {#if c.usarTope}<label>Tope diario (00:00 UTC)<input type="number" min="1" max="1000000" step="1" required bind:value={c.tope} /></label>{/if}
              <label class="opcion"><input type="checkbox" role="switch" bind:checked={c.usarEscalera} />Usar una escalera de modelos</label>
              {#if c.usarEscalera}
                {#each proveedores as p (p)}<label>Modelos de {nombres[p]}<input type="text" maxlength="1031" bind:value={c.modelos[p]} /></label>{/each}
                <p class="ayuda">Escribe entre 2 y 8 modelos por proveedor, separados por comas y ordenados de menor a mayor costo.</p>
              {/if}
            {/if}
          </fieldset>
        </form>
      </Tarjeta>
      {#if !esGasto}
        <Tarjeta titulo="Disponibilidad por cuenta">
          {#if c.cuentas.length}
            <label>Cuenta<select disabled={c.ocupado} value={c.seleccion} onchange={e => { c.seleccion = e.currentTarget.value; void c.ejecutar(() => c.identificar()); }}>
              {#each c.cuentas as x (`${x.proveedor}:${x.id}`)}<option value={`${x.proveedor}:${x.id}`}>{nombres[x.proveedor]} · {x.nombre}</option>{/each}
            </select></label>
            {#if c.clave}
              <p role="status">{estadoBloqueo(c.bloqueo)}</p>
              {#if c.lectura}
                {#if c.lectura.motivo}<p role="status">{c.lectura.motivo}</p>{/if}
                <ul>{#each ventanas(c.lectura) as v}
                  {#if v.tokensLocales !== null}
                    <li>{v.nombre === 'Sesión' ? 'Últimas 5 horas' : 'Últimos 7 días'} · {v.tokensLocales.toLocaleString('es-CR')} tokens locales</li>
                  {:else}
                    <li>{v.nombre} · {v.restante === null ? v.motivo : `${v.restante}% disponible`} · Reinicio {v.reinicio}</li>
                  {/if}
                {/each}</ul>
              {/if}
              {#if c.cuenta?.proveedor === 'codex'}
                <button class="b control-vista" disabled={c.ocupado} onclick={() => c.ejecutar(() => c.identificar(true))}>Consultar disponibilidad en Cuotas</button>
              {:else}
                <p class="ayuda">Cuotas aún no puede confirmar la disponibilidad de este proveedor.</p>
              {/if}
              {#if c.bloqueo}
                <label class="opcion"><input type="checkbox" disabled={c.ocupado} bind:checked={c.confirmado} />Comprobé que esta cuenta volvió a tener cuota</label>
                <button class="b control-vista" disabled={c.ocupado || !c.confirmado} onclick={() => c.ejecutar(() => c.confirmar())}>Confirmar disponibilidad de esta cuenta</button>
              {/if}
            {/if}
          {:else if c.ocupado}
            <EstadoVacio tipo="cargando" titulo="Cargando cuentas…" />
          {:else}
            <EstadoVacio icono="modelo" titulo={c.cuentasLeidas ? 'Sin cuentas disponibles' : 'No se pudieron cargar las cuentas'}>
              <button class="b control-vista" onclick={() => c.ejecutar(() => c.actualizar())}>Actualizar estado</button>
            </EstadoVacio>
          {/if}
        </Tarjeta>
      {/if}
    </div>
  {/if}
  <ComoFunciona>
    {#if esGasto}
      <p>El límite diario se renueva a las 00:00 UTC. Solo aplica a Claude Code 2.1.217 o posterior. Con el límite activo, las misiones de Codex y Gravity se pausan antes de llamar al proveedor.</p>
      <p>Cada llamada reserva su importe completo, incluso si falla o usa menos. La última reserva se reduce al saldo disponible. Cambiar el límite conserva las reservas del día y las llamadas que ya comenzaron.</p>
    {:else}
      <p>Las reglas se aplican a las misiones de todos los proyectos de este equipo. El tope de invocaciones se comparte entre los proveedores y se renueva a las 00:00 UTC. Una reserva cuenta aunque el proceso falle al arrancar.</p>
      <p>Las llamadas por proveedor vienen de los recibos y del historial de intentos del motor. La reserva diaria corresponde a las reglas de Cupos.</p>
      <p>La escalera reemplaza el modelo elegido para cada rol. Si falla el CLI, el siguiente turno sube un peldaño. La falta de cuota o sesión conserva el modelo y el proveedor.</p>
      <p>Si habilitas el recuerdo, los bloqueos registrados pausan las misiones. Al llegar el reinicio o después de confirmar disponibilidad, usa Continuar en Tareas.</p>
    {/if}
  </ComoFunciona>
</PaginaHerramienta>

<style>
  fieldset { border:0; padding:0; margin:0; }
  .columnas { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,20rem),1fr)); gap:14px; }
  label.opcion { display:flex; align-items:center; gap:10px; min-height:var(--h-control); color:var(--txt); }
  li + li { border-top:1px solid var(--linea); }
</style>
