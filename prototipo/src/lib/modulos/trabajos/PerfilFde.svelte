<script lang="ts">
  import { trabajos } from '$lib/estado';

  const perfil = $derived(trabajos.perfil);

  function textoEstrellas(n: number) {
    return '★'.repeat(n) + '☆'.repeat(Math.max(0, 5 - n));
  }
</script>

{#if perfil}
  <div class="blq">
    <div class="trab-fila" style="align-items:flex-start;gap:18px">
      <div class="perfil-izq">
        <div class="trab-avatar" aria-hidden="true">{perfil.iniciales}</div>
        <div>
          <span class="mono">{perfil.verificado ? 'FDE verificado' : 'FDE'}</span>
          <h2 class="nombre">{perfil.nombre}</h2>
          <p class="sub-perfil">
            {perfil.especialidad} · {perfil.pais} · {perfil.idiomas.join(', ')}
          </p>
        </div>
      </div>

      <div class="perfil-der">
        <span class="mono">Puntuación Castor</span>
        <div class="trab-punt">{perfil.puntuacion.toFixed(1)}</div>
        <span class="trab-chip v">{perfil.nivel}</span>
      </div>
    </div>

    <div class="trab-grid2" style="margin-top:20px">
      <div class="caja">
        <span class="mono">De qué se compone</span>
        {#each perfil.senales as s (s.etiqueta)}
          <div class="senal">
            <div class="trab-fila">
              <span>{s.etiqueta}</span>
              <b>{s.valor}</b>
            </div>
            <div class="trab-barra" aria-hidden="true">
              <i style:width={`${s.porcentaje}%`}></i>
            </div>
          </div>
        {/each}
      </div>

      <div class="caja">
        <span class="mono">Trabajos recientes</span>
        {#each perfil.recientes as r (r.titulo)}
          <div class="trab-hito">
            <i class="trab-pt ok" aria-hidden="true"></i>
            <div>
              <b>{r.titulo}</b>
              <div class="rec-sub">
                {r.sector} ·
                <span class="est" aria-label={`${r.estrellas} de 5 estrellas`}>{textoEstrellas(r.estrellas)}</span>
                {#if r.nota} · {r.nota}{/if}
              </div>
            </div>
          </div>
        {/each}
      </div>
    </div>

    <p class="trab-nota">
      Los requisitos cumplidos salen del brief original: Castor compara lo prometido con lo entregado.
    </p>
  </div>
{/if}

<style>
  .perfil-izq { display: flex; gap: 14px; align-items: center; }
  .nombre { font-size: 22px; margin: 2px 0 4px; }
  .sub-perfil { margin: 0; color: var(--tx-2); font-size: 13.5px; }
  .perfil-der { text-align: right; display: flex; flex-direction: column; align-items: flex-end; gap: 4px; }
  .caja {
    background: var(--bloque-2);
    border-radius: var(--r-md);
    padding: 16px;
    border: 1px solid var(--line);
  }
  .senal { margin-top: 12px; }
  .rec-sub { color: var(--tx-3); font-size: 12.5px; margin-top: 2px; }
  .est { color: var(--t-ambar-tx); letter-spacing: 1px; }
</style>
