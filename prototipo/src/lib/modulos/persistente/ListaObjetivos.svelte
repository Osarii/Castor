<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { requiereAtencionOperador, etiquetaEstadoObjetivo } from './modelo';
  import type { ObjetivoPersistente } from './contrato';
  let { objetivosFiltrados, seleccionado, seleccionadoId = $bindable() }: {
    objetivosFiltrados: ObjetivoPersistente[];
    seleccionado: ObjetivoPersistente | null;
    seleccionadoId: string | null;
  } = $props();
</script>
      <aside class="col-lista">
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
                onclick={() => (seleccionadoId = o.id)}
              >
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

                <strong class="titulo-obj">{o.titulo}</strong>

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
      </aside>


<style>
  .col-lista {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .lista-tarjetas {
    list-style: none;
    padding: 0;
    margin: 0;
    display: grid;
    gap: 10px;
  }
  .tarjeta-obj {
    width: 100%;
    background: var(--panel);
    border: 1px solid var(--linea);
    border-radius: var(--r-md);
    padding: 14px;
    display: grid;
    gap: 8px;
    text-align: left;
    transition:none;
  }
  .tarjeta-obj:hover {
    border-color: var(--linea2);
    background: var(--panel);
  }
  .tarjeta-obj.seleccionada {
    border-color: var(--pri-t);
    box-shadow: 0 0 0 1px var(--pri);
  }
  .tarjeta-obj.urgente {
    border-color: var(--atn);
    box-shadow: 0 0 0 1px var(--atn);
  }
  .cab-tarjeta {
    display: flex;
    justify-content: space-between;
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
    justify-content: space-between;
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
