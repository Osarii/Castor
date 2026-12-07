<script lang="ts">
  import { tareasUI, cargarTareas, type TareaVisible } from '$lib/estado';
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  import { etiquetaEstadoObjetivo, etiquetaEstadoTarea } from '$lib/servicios/objetivos';
  import { plegable } from '$lib/ui/transicion';
  import { estiloHaz } from '$lib/ui/hazBordeModelo';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import { avisoObjetivo, resumenCuentas } from './modelo';
  import { estadoHazSeguimiento, metricasSeguimiento } from './coordinadorVistaModelo';

  let { proyecto, vinculados, ocupado, deteniendo, continuar, detener }: {
    proyecto: string; vinculados: TareaVisible[]; ocupado: boolean; deteniendo: string[];
    continuar: (id: string, tarea?: string) => void;
    detener: (id: string) => Promise<void>;
  } = $props();
  const metricas = $derived(metricasSeguimiento(vinculados));
</script>

<Tarjeta>
  <header>
    <h3>Seguimiento</h3>
    <button class="control-vista" disabled={ocupado || tareasUI.cargando} onclick={() => void cargarTareas(true)}>Actualizar estados</button>
  </header>
  {#if tareasUI.error}<p class="error" role="alert">{tareasUI.error}</p>{/if}
  {#if vinculados.length}
    <div class="metricas">
      <TarjetaMetrica etiqueta="Objetivos en curso" valor={metricas.enCurso} />
      <TarjetaMetrica etiqueta="Fases que te necesitan" valor={metricas.necesitan} />
      <TarjetaMetrica etiqueta="Objetivos verificados" valor={metricas.verificados} />
    </div>
    {#each vinculados as v (v.id)}
      {@const color = estiloHaz(estadoHazSeguimiento(v.objetivo.estado))?.color}
      <Tarjeta>
        <header>
          <div class="identidad">
            <h4>{v.titulo}</h4>
            <span class="estado" style:--color-estado={color}>
              {#if color}<i aria-hidden="true"></i>{/if}{etiquetaEstadoObjetivo(v.objetivo.estado)}
            </span>
          </div>
          <div class="acciones">
            <button class="control-vista" disabled={ocupado || v.objetivo.cancelado || v.objetivo.estado === 'verificado'} onclick={() => continuar(v.id)}>Confirmar y continuar objetivo</button>
            <button class="control-vista" disabled={deteniendo.includes(v.id)} onclick={() => void detener(v.id)}>{deteniendo.includes(v.id) ? 'Deteniendo…' : 'Detener'}</button>
          </div>
        </header>
        {#if avisoObjetivo(v.objetivo)}<p role="status">{avisoObjetivo(v.objetivo)}</p>{/if}
        <p>Cuentas: {resumenCuentas(v.objetivo) || 'Predeterminadas del motor'}</p>
        <ol aria-label="Fases del objetivo">
          {#each v.objetivo.tareas as t (t.id)}
            {@const estado = estadoHazSeguimiento(t.estado, t.revision_manual)}
            {@const colorFase = estiloHaz(estado)?.color}
            <li>
              <div class="fase">
                <button class="control-vista" type="button" onclick={() => abrirTareaTablero(proyecto, v.id, t.id)}>{t.id}</button>
                <span class="estado" style:--color-estado={colorFase}>
                  {#if colorFase}<i aria-hidden="true"></i>{/if}{etiquetaEstadoTarea(t.estado)}
                </span>
                {#if estado === 'necesita'}
                  <button class="control-vista lanzar" disabled={ocupado} onclick={() => continuar(v.id, t.id)}>Confirmar y lanzar fase {t.id}</button>
                {/if}
              </div>
              {#if t.motivo}<p>{t.motivo}</p>{/if}
            </li>
          {/each}
        </ol>
      </Tarjeta>
    {/each}
  {:else if proyecto && !tareasUI.cargado && tareasUI.cargando}
    <CargaEscritorio mensaje="Cargando seguimiento…" />
  {:else if !proyecto || !tareasUI.error}
    <EstadoVacio titulo={proyecto ? 'Todavía no hay objetivos de este proyecto' : 'Elige un proyecto para ver su seguimiento'} />
  {/if}
</Tarjeta>

<style>
  header,.acciones,.fase { display:flex; align-items:center; flex-wrap:wrap; gap:6px 10px; }
  header { justify-content:space-between; }
  h3,h4,p { margin:0; overflow-wrap:anywhere; }
  h3,h4 { font-size:var(--f-base); }
  p,.estado { font-size:var(--f-sec); color:var(--txt2); }
  .error { color:var(--rojo); }
  .identidad { display:grid; gap:6px; min-width:0; }
  .metricas { display:grid; grid-template-columns:repeat(auto-fit, minmax(min(100%, 8rem), 1fr)); gap:8px; }
  .estado { display:inline-flex; align-items:center; gap:5px; }
  i { flex:none; width:7px; height:7px; border-radius:50%; background:var(--color-estado); }
  ol { list-style:none; margin:0; padding:0; }
  li { border-top:1px solid var(--linea); padding-block:6px; min-width:0; }
  li p { margin-top:4px; }
  .lanzar { margin-inline-start:auto; }
  button { white-space:normal; text-align:start; overflow-wrap:anywhere; }
</style>
