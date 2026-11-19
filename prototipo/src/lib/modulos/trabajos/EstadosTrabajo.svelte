<script lang="ts">
  import { filtrarSector, irVistaTrabajos } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';

  function limpiarYVolver() {
    filtrarSector('Todos');
    irVistaTrabajos('tablero');
  }
</script>

<div class="blq">
  <span class="mono">Resiliencia y recuperación</span>
  <h2 class="titulo">Estados vacíos y de error</h2>
  <p class="intro-txt">
    Tres escenarios clave del flujo con diagnóstico claro y acciones directas para continuar sin bloqueo.
  </p>

  <div class="trab-grid3">
    <article class="card">
      <div>
        <div class="trab-fila" style="margin-bottom:12px">
          <div class="ic-box" aria-hidden="true"><Icono nombre="maletin" /></div>
          <span class="trab-chip">Estado vacío</span>
        </div>
        <span class="mono">Tablero FDE</span>
        <h3>No hay trabajos con estos filtros</h3>
        <p class="desc">
          Ahora mismo no hay proyectos abiertos en Comercio para ese rango. Limpia los filtros o activa avisos para enterarte cuando se publique uno.
        </p>
      </div>
      <div class="acc">
        <button type="button" class="btn btn-pri ancho" onclick={limpiarYVolver}>Limpiar filtros</button>
        <button type="button" class="btn ancho">Activar avisos por sector</button>
      </div>
    </article>

    <article class="card">
      <div>
        <div class="trab-fila" style="margin-bottom:12px">
          <div class="ic-box warn" aria-hidden="true"><Icono nombre="onda" /></div>
          <span class="trab-chip a">Baja claridad · 28%</span>
        </div>
        <span class="mono">Transcripción</span>
        <h3>No pudimos entender bien el audio</h3>
        <p class="desc">
          Detectamos ruido de fondo o volumen muy bajo y el brief quedó incompleto. Graba de nuevo en un lugar tranquilo o escribe los puntos clave.
        </p>
      </div>
      <div class="acc">
        <button type="button" class="btn btn-pri ancho" onclick={() => irVistaTrabajos('audio')}>Grabar de nuevo</button>
        <button type="button" class="btn ancho">Escribir el problema</button>
      </div>
    </article>

    <article class="card">
      <div>
        <div class="trab-fila" style="margin-bottom:12px">
          <div class="ic-box err" aria-hidden="true"><Icono nombre="micOff" /></div>
          <span class="trab-chip e">Permiso denegado</span>
        </div>
        <span class="mono">Micrófono bloqueado</span>
        <h3>El navegador bloqueó el micrófono</h3>
        <p class="desc">
          Sin permiso no podemos grabar directo aquí, pero puedes habilitarlo o subir un archivo de audio.
        </p>
        <ol class="pasos-err">
          <li>Abre el ícono de permisos junto a la dirección.</li>
          <li>Cambia «Micrófono» a «Permitir» y recarga.</li>
        </ol>
      </div>
      <div class="acc">
        <button type="button" class="btn btn-pri ancho" onclick={() => irVistaTrabajos('audio')}>Subir un archivo de audio</button>
        <button type="button" class="btn ancho">Reintentar permiso</button>
      </div>
    </article>
  </div>
</div>

<style>
  .titulo { font-size: 20px; margin: 4px 0 6px; }
  .intro-txt { color: var(--tx-2); margin: 0 0 18px; }
  .card {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 14px;
    background: var(--bloque-2);
    border-radius: var(--r-md);
    padding: 16px;
    border: 1px solid var(--line);
  }
  .card h3 { margin: 6px 0; font-size: 15.5px; }
  .desc { margin: 0; color: var(--tx-2); font-size: 13.5px; }
  .ic-box {
    width: 40px;
    height: 40px;
    border-radius: 12px;
    display: grid;
    place-items: center;
    background: var(--bloque);
    color: var(--t-punt);
    border: 1px solid var(--line);
  }
  .ic-box.warn { background: var(--ambar-bg); color: var(--t-ambar-tx); border-color: transparent; }
  .ic-box.err { background: var(--t-rojo-bg); color: var(--t-rojo-tx); border-color: transparent; }
  .pasos-err { margin: 8px 0 0; padding-left: 18px; color: var(--tx-2); font-size: 13px; display: grid; gap: 3px; }
  .acc { display: flex; flex-direction: column; gap: 8px; }
  .ancho { width: 100%; justify-content: center; }
</style>
