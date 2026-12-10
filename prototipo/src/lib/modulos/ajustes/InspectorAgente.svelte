<script lang="ts">
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  import type { InstalacionAgente } from '$lib/servicios/registroAgentes';
  import { ventanas, type Lectura } from '../cuotas/modelo';
  import Icono from '$lib/ui/Icono.svelte';
  import CuotaAgente from './CuotaAgente.svelte';
  import { camposConfiguracion, iconoHistorial, textoCorrida, textosAccion, type FilaAgente, type HistorialAgente } from './registroAgentesModelo';

  let { fila, cuenta, cuota, ahora, historial, instalacion, modelos, ejecutar, bloqueado, operacion }: {
    fila: FilaAgente; cuenta?: string; cuota?: Lectura; ahora: number; historial?: HistorialAgente[];
    instalacion?: InstalacionAgente | null; modelos?: string[]; ejecutar: () => void; bloqueado: boolean;
    operacion?: { texto: string; pendiente: boolean; error?: boolean };
  } = $props();
  const campos = $derived(camposConfiguracion(fila, instalacion, modelos));
  const tieneCuota = $derived(ventanas(cuota, ahora).some(v => (v.restante != null && !v.reinicioPasado) || v.tokensLocales != null));
  const lineaTiempo = $derived.by(() => {
    const cautelas: HistorialAgente[] = ventanas(cuota, ahora)
      .filter(v => v.restante === 0 && !v.reinicioPasado)
      .map(v => ({ id: `cuota:${v.nombre}`, fecha: cuota?.recibidoEn ?? undefined,
        resultado: 'Cuota agotada', detalle: v.nombre }));
    return [...(historial ?? []), ...cautelas].sort((a, b) => (b.fecha ?? 0) - (a.fecha ?? 0));
  });
  const ultimoModelo = $derived(historial?.find(c => c.modelo)?.modelo);
</script>

<section>
  <h3>Estado</h3>
  <p>{fila.estado}</p>
  {#if cuenta}<p>{cuenta}</p>{/if}
  {#if fila.motivo}<p class="seleccionable">{fila.motivo}</p>{/if}
  {#each fila.actividad ?? [] as trabajo}
    <p>{[trabajo.proyecto, trabajo.fase?.texto, trabajo.etapa].filter(Boolean).join(' · ')}</p>
    {#if trabajo.fase}
      {@const destino = trabajo.fase.destino}
      <button class="control-vista" onclick={() => abrirTareaTablero(...destino)}>Ir a la fase</button>
    {/if}
  {/each}
  {#if fila.accion && fila.activo && (fila.grupo === 'listos' || fila.grupo === 'api')}
    <button class="control-vista" onclick={ejecutar} disabled={bloqueado}>{textosAccion[fila.accion]}</button>
  {/if}
  {#if operacion}<p class="seleccionable" role={operacion.error ? 'alert' : 'status'}>{operacion.texto}</p>{/if}
</section>
{#if tieneCuota || fila.modelo || ultimoModelo}
  <section>
    <h3>Uso y cuota</h3>
    {#if fila.modelo}<p>Modelo configurado · {fila.modelo}</p>
    {:else if ultimoModelo}<p>Último modelo registrado · {ultimoModelo}</p>{/if}
    <CuotaAgente {cuota} {ahora} />
  </section>
{/if}
{#if lineaTiempo.length}
  <section>
    <h3>Historial reciente</h3>
    <ol>
      {#each lineaTiempo as corrida (corrida.id)}
        <li class="evento" class:termino={corrida.resultado === 'Terminó'} class:fallo={corrida.resultado === 'Con errores'} class:cuota={corrida.resultado === 'Cuota agotada'}>
          <Icono nombre={iconoHistorial(corrida.resultado)} tamano={14} />
          {#if corrida.destino}
            {@const destino = corrida.destino}
            <button class="fila-vista" onclick={() => abrirTareaTablero(...destino)}>{textoCorrida(corrida, ahora)}</button>
          {:else}{textoCorrida(corrida, ahora)}{/if}
        </li>
      {/each}
    </ol>
  </section>
{/if}
{#if campos.length}
  <section>
    <h3>Configuración</h3>
    <dl>
      {#each campos as [etiqueta, valor] (etiqueta)}
        <dt>{etiqueta}</dt><dd class="seleccionable">{valor}</dd>
      {/each}
    </dl>
  </section>
{/if}

<style>
  section { padding-block:10px; border-top:1px solid var(--linea); font-size:var(--f-sec); }
  h3 { margin:0 0 6px; color:var(--txt2); font-size:var(--f-sec); font-weight:600; }
  p, dl, ol { margin:0; }
  p + p, p + button { margin-top:6px; }
  p, dd { overflow-wrap:anywhere; }
  dl { display:grid; gap:3px; }
  dt { color:var(--txt3); }
  dd { margin:0 0 5px; white-space:pre-line; }
  ol { padding:0; list-style:none; }
  .evento { position:relative; display:grid; grid-template-columns:14px minmax(0,1fr); align-items:start; gap:8px; padding-block:5px; }
  .evento:not(:last-child)::after { content:''; position:absolute; inset-block:21px -3px; inset-inline-start:6px; border-inline-start:1px solid var(--linea2); }
  .evento :global(.ic) { margin-block-start:2px; color:var(--txt2); }
  .termino :global(.ic) { color:var(--ok); }
  .fallo :global(.ic) { color:var(--rojo); }
  .cuota :global(.ic) { color:var(--atn); }
  li button { width:100%; padding:3px; text-align:start; }
  [role='alert'] { color:var(--rojo); }
</style>
