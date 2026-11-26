<script lang="ts">
  import { irVistaTrabajos, trabajos } from '$lib/estado';
  import AnilloPuntuacion from '$lib/ui/AnilloPuntuacion.svelte';
  import Icono from '$lib/ui/Icono.svelte';

  const perfil = $derived(trabajos.perfil);
  const senalesTop = $derived(perfil ? perfil.senales.slice(0, 3) : []);
</script>

{#if perfil}
  <div class="trab-hoja">
    <span class="mono">{perfil.verificado ? 'Perfil verificado' : 'Perfil FDE'}</span>
    <h2 class="trab-h2">{perfil.nombre}</h2>
    <p class="trab-guia">{perfil.especialidad} · {perfil.pais}</p>

    {#if perfil.puntuacion > 0}
      <div class="top">
        <AnilloPuntuacion valor={perfil.puntuacion} maximo={5} subtitulo="de 5" />

        <div class="senales">
          {#each senalesTop as s (s.etiqueta)}
            <div>
              <span>{s.etiqueta}</span>
              <b>{s.valor}</b>
            </div>
          {/each}
        </div>
      </div>
    {:else}
      <p class="trab-guia">Sin calificaciones todavía.</p>
    {/if}

    <div class="recientes">
      <p class="mono">Trabajos recientes</p>
      {#if perfil.recientes.length === 0}
        <p class="trab-guia" style="margin-top:6px">Aún no hay trabajos cerrados.</p>
      {:else}
        <ul class="lista-rec">
          {#each perfil.recientes as r (r.titulo)}
            <li>
              <span>{r.titulo}</span>
              <span class="mono">{r.sector} · {r.estrellas.toFixed(1)}</span>
            </li>
          {/each}
        </ul>
      {/if}
    </div>

    <div class="atajos-perfil">
      <button type="button" class="trab-sec" onclick={() => irVistaTrabajos('vincular')}>
        <Icono nombre="qr" />Vincular mi celular
      </button>
      <button type="button" class="trab-sec" onclick={() => irVistaTrabajos('privacidad')}>
        <Icono nombre="candado" />Privacidad
      </button>
    </div>

    <div class="trab-acciones">
      <button type="button" class="trab-cta" onclick={() => irVistaTrabajos('tablero')}>
        Ver trabajos disponibles
      </button>
    </div>
  </div>
{/if}

<style>
  .top {
    display: flex;
    gap: 24px;
    align-items: center;
    flex-wrap: wrap;
    margin: 12px 0 20px;
  }
  .senales { display: grid; gap: 10px; flex: 1; min-width: 180px; }
  .senales div {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    font-size: 0.875rem;
    border-bottom: 1px solid var(--linea);
    padding-bottom: 6px;
  }
  .recientes { margin-top: 4px; }
  .lista-rec { list-style: none; padding: 0; margin: 8px 0 0; display: grid; gap: 8px; }
  .lista-rec li {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    border-radius: 12px;
    background: var(--panel);
    font-size: 0.84375rem;
  }
  .atajos-perfil {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-top: 16px;
  }
  @media (max-width: 400px) {
    .atajos-perfil { grid-template-columns: 1fr; }
  }
</style>
