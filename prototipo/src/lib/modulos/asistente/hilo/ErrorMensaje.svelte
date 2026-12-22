<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import { aparecer } from '$lib/ui/movimiento';
  import type { OpcionCuenta } from '../cuentasConversar';
  import { accionErrorHilo } from './partesModelo';

  let {
    error,
    hayProveedor,
    puedeReintentar = false,
    deshabilitado = false,
    alReintentar,
    alComprobarSesion,
    cuentas = [],
    alElegirCuenta,
  }: {
    error: string;
    hayProveedor: boolean;
    puedeReintentar?: boolean;
    deshabilitado?: boolean;
    alReintentar?: () => void;
    alComprobarSesion?: () => void;
    cuentas?: readonly OpcionCuenta[];
    alElegirCuenta?: (id: string) => void;
  } = $props();

  const accion = $derived(accionErrorHilo(error, hayProveedor, puedeReintentar));
</script>

<div class="error-hilo" role="alert" use:aparecer={{ vars: { opacidad: 0, y: 4 }, dur: 0.14, fundirReducido: true }}>
  <span class="icono-error" aria-hidden="true">
    <Icono nombre="alerta" tamano={15} />
  </span>
  <div class="cuerpo-error">
    <p class="motivo-error seleccionable">{error}</p>
    {#if accion === 'sesion' && alElegirCuenta && cuentas.length}
      <div class="otras-cuentas" role="group" aria-label="Otras cuentas de Claude con la sesión iniciada">
        {#each cuentas as cuenta (cuenta.id)}
          <BotonPagina variante="suave" tamano="fila" disabled={deshabilitado} onclick={() => alElegirCuenta(cuenta.id)}>
            Usar «{cuenta.nombre}»
          </BotonPagina>
        {/each}
      </div>
    {/if}
  </div>
  {#if accion === 'sesion' && alComprobarSesion}
    <BotonPagina variante="suave" tamano="fila" disabled={deshabilitado} onclick={alComprobarSesion}>
      Comprobar sesión
    </BotonPagina>
  {:else if accion === 'reintentar' && alReintentar}
    <BotonPagina variante="suave" tamano="fila" disabled={deshabilitado} onclick={alReintentar}>
      <Icono nombre="reintentar" tamano={14} />Reintentar
    </BotonPagina>
  {/if}
</div>

<style>
  .error-hilo {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: 10px 12px;
    width: 100%;
    max-width: min(100%, 72ch);
    padding: 4px 0 4px 14px;
    border: 0;
    border-inline-start: 2px solid var(--figura-atencion);
    color: var(--txt);
  }

  .icono-error {
    display: grid;
    place-items: center;
    flex: none;
    margin-top: 3px;
    color: var(--hoy-rojo-texto);
  }

  .cuerpo-error {
    flex: 1;
    min-width: 180px;
  }

  .otras-cuentas {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-block-start: 10px;
  }

  .motivo-error {
    margin: 0;
    font-size: 15px;
    line-height: 1.5;
    color: var(--hoy-rojo-texto);
    overflow-wrap: anywhere;
    -webkit-user-select: text;
    user-select: text;
  }
</style>
