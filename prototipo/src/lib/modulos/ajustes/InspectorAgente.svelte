<script lang="ts">
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  import type { InstalacionAgente } from '$lib/servicios/registroAgentes';
  import { ventanas, type Lectura } from '../cuotas/modelo';
  import type { AgenteActivo } from '$lib/shell/armazonModelo';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import CuotaAgente from './CuotaAgente.svelte';
  import { camposConfiguracion, iconoHistorial, motivoVisibleAgente, textoCorrida, textosAccion, type FilaAgente, type HistorialAgente } from './registroAgentesModelo';

  let { fila, cuenta, cuota, ahora, historial, instalacion, modelos, tituloTrabajo, ejecutar, bloqueado, operacion }: {
    fila: FilaAgente; cuenta?: string; cuota?: Lectura; ahora: number; historial?: HistorialAgente[];
    instalacion?: InstalacionAgente | null; modelos?: string[]; tituloTrabajo: (trabajo: AgenteActivo) => string; ejecutar: () => void; bloqueado: boolean;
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
  <p class="estado" class:en-marcha={fila.grupo === 'trabajando'}
    class:atencion={fila.estado === 'Requiere atención' && !(fila.api && fila.accion === 'llave') && fila.instalado}>
    {fila.api && fila.accion === 'llave' ? 'Sin llave' : fila.grupo === 'ausentes' ? 'Sin instalar' : fila.estado}
  </p>
  {#if cuenta}<p>{cuenta}</p>{/if}
  {#if fila.motivo}<p class="seleccionable">{motivoVisibleAgente(fila)}</p>{/if}
  {#each fila.actividad ?? [] as trabajo}
    <p>{[trabajo.proyecto, tituloTrabajo(trabajo), trabajo.etapa].filter(Boolean).join(' · ')}</p>
    {#if trabajo.fase}
      {@const destino = trabajo.fase.destino}
      <BotonPagina tamano="fila" variante="suave" onclick={() => abrirTareaTablero(...destino)}>Ir a la fase</BotonPagina>
    {/if}
  {/each}
  {#if fila.accion && fila.grupo !== 'trabajando'}
    <BotonPagina tamano="fila" variante="suave" onclick={ejecutar} disabled={bloqueado}>{textosAccion[fila.accion]}</BotonPagina>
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
            <button class="enlace-fase" onclick={() => abrirTareaTablero(...destino)}>{textoCorrida(corrida, ahora)}</button>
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
  section { display:grid; justify-items:start; gap:6px; min-width:0; margin-block:20px; font-size:14px; }
  h3 { margin:0; color:var(--hoy-titulo); font:700 20px var(--titulo); }
  p, dl, ol { margin:0; }
  p, dd, li { overflow-wrap:anywhere; }
  p { color:var(--txt2); }
  section > :global(.boton-pagina) { margin-block:3px; }
  section :global(.ventana) { width:100%; }
  .estado { font-weight:600; }
  .en-marcha { color:var(--hoy-verde); }
  .atencion, [role='alert'] { color:var(--hoy-rojo-texto); }
  dl { display:grid; gap:3px; }
  dt { color:var(--txt2); }
  dd { margin:0 0 6px; white-space:pre-line; }
  ol { padding:0; list-style:none; }
  .evento { display:grid; grid-template-columns:14px minmax(0,1fr); align-items:start; gap:8px; padding-block:5px; }
  .evento :global(.ic) { margin-block-start:3px; color:var(--txt2); }
  .fallo :global(.ic), .cuota :global(.ic) { color:var(--hoy-rojo-texto); }
  .enlace-fase { border-radius:5px; text-align:start; }
  .enlace-fase:hover { background:var(--hoy-fila); }
  .enlace-fase:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
</style>
