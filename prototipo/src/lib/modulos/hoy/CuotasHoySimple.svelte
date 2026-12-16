<script lang="ts">
  import { usarNavegacion } from '$lib/estado';
  import type { ResumenCuotaCuenta } from '$lib/servicios/planVivo';
  import IconoAgente from '$lib/ui/IconoAgente.svelte';
  import { anilloProgreso, contar, superficieHover } from '$lib/ui/movimiento';

  const RADIO = 22;
  const CIRCUNFERENCIA = 2 * Math.PI * RADIO;

  let {
    cuotas,
    consumoLinea,
  }: {
    cuotas: readonly ResumenCuotaCuenta[];
    consumoLinea: string | null;
  } = $props();

  const nav = usarNavegacion();

  function porcentajeTarjeta(c: ResumenCuotaCuenta): number | null {
    if (c.sesion_disponible != null) return c.sesion_disponible;
    if (c.semana_disponible != null) return c.semana_disponible;
    return null;
  }

  function textoReinicioTarjeta(c: ResumenCuotaCuenta): string {
    if (c.sesion_disponible != null) {
      return c.sesion_reinicio_texto ?? 'Sin hora de reinicio';
    }
    if (c.semana_disponible != null) {
      return c.semana_reinicio_texto ?? 'Ventana semanal';
    }
    return c.motivo || 'Cuota sin dato';
  }
</script>

<section id="cuotas-hoy" class="seccion-cuotas" aria-labelledby="titulo-cuotas-hoy">
  <div class="cabecera-seccion">
    <h3 id="titulo-cuotas-hoy">Cuotas</h3>
    {#if consumoLinea}
      <button
        type="button"
        class="consumo-hoy"
        onclick={() => nav.irSeccion('consumo')}
        title="Ver detalle del consumo de hoy"
      >
        {consumoLinea}
      </button>
    {/if}
  </div>

  {#if cuotas.length}
    <ul class="cuadricula-cuotas">
      {#each cuotas as c (c.id)}
        {@const pct = porcentajeTarjeta(c)}
        {@const soloSemana = c.sesion_disponible == null && c.semana_disponible != null}
        <li class="cuota-item">
          <button
            type="button"
            class="tarjeta-cuota"
            data-fila
            data-tono={c.tono}
            use:superficieHover
            onclick={() => nav.irSeccion('cuotas')}
            aria-label={`${c.proveedor_nombre} · ${c.cuenta_nombre} · ${pct != null ? `${pct} % disponible` : 'sin dato'}`}
          >
            <div class="anillo-cuota" aria-hidden="true">
              <svg viewBox="0 0 54 54">
                <circle class="pista" cx="27" cy="27" r={RADIO} />
                {#if pct != null}
                  <circle
                    class="valor"
                    cx="27"
                    cy="27"
                    r={RADIO}
                    use:anilloProgreso={{ porcentaje: pct, circunferencia: CIRCUNFERENCIA }}
                  />
                {/if}
              </svg>
              <span class="porcentaje">
                {#if pct != null}
                  <span use:contar={{ valor: pct, entrada: true, cambios: true }}>{pct}</span>%
                {:else}
                  —
                {/if}
              </span>
            </div>

            <div class="info-cuota">
              <div class="identidad-cuota">
                <span class="icono-agente">
                  <IconoAgente agente={c.proveedor || c.proveedor_nombre} tamano={16} />
                </span>
                <strong>{c.proveedor_nombre}</strong>
                <span class="cuenta-nombre">{c.cuenta_nombre}</span>
              </div>
              <small class="reinicio" title={textoReinicioTarjeta(c)}>{textoReinicioTarjeta(c)}</small>
              <small class="semana">{#if !soloSemana && c.semana_disponible != null}Semana · {c.semana_disponible}%{:else}&nbsp;{/if}</small>
            </div>
          </button>
        </li>
      {/each}
    </ul>
  {:else}
    <p class="vacio">Sin cuentas con datos de cuota todavía.</p>
  {/if}
</section>

<style>
  .seccion-cuotas {
    display: grid;
    gap: 12px;
    padding-top: 16px;
    border-top: 1px solid var(--linea);
  }
  .cabecera-seccion {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }
  h3 {
    margin: 0;
    font-size: 14px;
    font-weight: 650;
    color: var(--txt);
  }
  .consumo-hoy {
    padding: 2px 6px;
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--txt2);
    font: inherit;
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
  }
  .consumo-hoy:hover {
    color: var(--txt);
    background: var(--hover);
  }

  .cuadricula-cuotas {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 235px), 1fr));
    gap: 10px;
  }
  .cuota-item {
    min-width: 0;
    display: flex;
  }
  .tarjeta-cuota {
    position: relative;
    isolation: isolate;
    overflow: hidden;
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    height: 100%;
    min-height: 84px;
    padding: 12px 14px;
    border: 1px solid var(--linea);
    border-radius: var(--r-panel);
    background: var(--panel);
    color: var(--txt);
    text-align: start;
    font: inherit;
    cursor: pointer;
  }
  .tarjeta-cuota:hover {
    border-color: var(--linea2);
  }
  .tarjeta-cuota[data-tono='rojo'] { --color-cuota: var(--rojo); }
  .tarjeta-cuota[data-tono='ambar'] { --color-cuota: var(--atn); }
  .tarjeta-cuota[data-tono='verde'] { --color-cuota: var(--ok); }
  .tarjeta-cuota[data-tono='neutro'] { --color-cuota: var(--linea2); }

  .anillo-cuota {
    position: relative;
    display: grid;
    place-items: center;
    width: 52px;
    height: 52px;
    flex: none;
  }
  .anillo-cuota svg,
  .porcentaje {
    grid-area: 1 / 1;
  }
  .anillo-cuota svg {
    width: 52px;
    height: 52px;
    transform: rotate(-90deg);
    display: block;
    overflow: visible;
  }
  .anillo-cuota circle {
    fill: none;
    stroke-width: 3.5;
    stroke-linecap: round;
  }
  .pista {
    stroke: color-mix(in srgb, var(--color-cuota) 18%, var(--linea));
  }
  .valor {
    stroke: var(--color-cuota);
  }
  .porcentaje {
    font-family: var(--mono);
    font-size: 12px;
    font-weight: 650;
    font-variant-numeric: tabular-nums;
    color: var(--txt);
    text-align: center;
  }

  .info-cuota {
    flex: 1;
    min-width: 0;
    display: grid;
    gap: 2px;
  }
  .identidad-cuota {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    white-space: nowrap;
  }
  .icono-agente {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    color: var(--txt2);
  }
  .identidad-cuota strong {
    font-size: 13px;
    font-weight: 650;
    color: var(--txt);
  }
  .cuenta-nombre {
    font-size: 12px;
    color: var(--txt2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .reinicio {
    font-size: 12px;
    color: var(--txt3);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .semana {
    font-size: 11px;
    color: var(--txt2);
    font-variant-numeric: tabular-nums;
  }
  .vacio {
    margin: 0;
    font-size: 12px;
    color: var(--txt3);
  }
</style>
