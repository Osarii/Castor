<script lang="ts">
  import SeccionPanel from '$lib/ui/SeccionPanel.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { requiereAtencionOperador, etiquetaEstadoObjetivo } from './modelo';
  import type { ObjetivoPersistente } from './contrato';
  let { objetivosFiltrados, seleccionado, seleccionadoId = $bindable() }: {
    objetivosFiltrados: ObjetivoPersistente[];
    seleccionado: ObjetivoPersistente | null;
    seleccionadoId: string | null;
  } = $props();
</script>
      <SeccionPanel titulo="Objetivos" detalle={String(objetivosFiltrados.length)}>
        <ul class="lista-tarjetas">
          {#each objetivosFiltrados as o (o.id)}
            {@const urgente = requiereAtencionOperador(o)}
            {@const verificadas = o.tareas.filter((t) => t.estado === 'verificada').length}
            <li>
              <button
                type="button"
                class="tarjeta-obj"
                class:seleccionada={seleccionado?.id === o.id}
                class:urgente
                aria-pressed={seleccionado?.id === o.id}
                onclick={() => (seleccionadoId = o.id)}
              >
                <strong class="titulo-obj">{o.titulo}</strong>
                <div class="cab-tarjeta">
                  <span class="mono id-corto">{o.id.slice(0, 8)}</span>
                  <span
                    class="badge-est"
                    class:curso={o.estado === 'en_curso'}
                    class:espera={urgente || o.estado === 'esperando_operador' || o.estado === 'bloqueado'}
                    class:verif={o.estado === 'verificado'}
                  >
                    {etiquetaEstadoObjetivo(o.estado)}
                  </span>
                </div>



                <div class="pie-tarjeta">
                  <span class="progreso-txt">
                    {verificadas}/{o.tareas.length} tareas verificadas
                  </span>
                  <span class="modo-txt mono">{o.politica.modo}</span>
                </div>

                {#if urgente}
                  <div class="aviso-urgente">
                    <Icono nombre="alerta" />
                    <span>Requiere atención del operador</span>
                  </div>
                {/if}
              </button>
            </li>
          {/each}
        </ul>
      </SeccionPanel>


<style>
  .lista-tarjetas { list-style:none; margin:0; padding:0; border:1px solid var(--linea); border-radius:var(--r-md); }
  li + li { border-top:1px solid var(--linea); }
  .tarjeta-obj { display:grid; gap:var(--s1); width:100%; min-height:44px; padding:var(--s2) var(--s3); text-align:left; min-width:0; overflow-wrap:anywhere; border-radius:var(--r-sm); }
  .tarjeta-obj:hover { background:var(--hover); }
  .tarjeta-obj.seleccionada { background:var(--sel); }
  @container objetivos (max-width:680px) { .lista-tarjetas { max-height: 10rem; overflow:auto; } }
  .cab-tarjeta {
    display: flex;
    flex-wrap: wrap;
    gap:var(--s1) var(--s2);
    align-items: center;
  }
  .id-corto {
    font-size: 0.6875rem;
    color: var(--txt3);
  }
  .titulo-obj {
    font-size: 0.90625rem;
    color: var(--txt);
    line-height: 1.35;
  }
  .pie-tarjeta {
    display: flex;
    flex-wrap: wrap;
    gap:var(--s1) var(--s2);
    font-size: 0.75rem;
    color: var(--txt2);
  }
  .aviso-urgente {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 0.71875rem;
    color: var(--atn);
    font-weight: 600;
  }

  .badge-est {
    padding: 3px 8px;
    border-radius: 99px;
    font: 600 0.6875rem var(--mono);
    background: var(--panel);
    color: var(--txt2);
  }
  .badge-est.curso {
    background: var(--sel);
    color: var(--pri-t);
  }
  .badge-est.espera {
    background: var(--atnf);
    color: var(--atn);
  }
  .badge-est.verif {
    background: color-mix(in srgb, var(--ok) 20%, transparent);
    color: var(--ok);
  }


</style>
