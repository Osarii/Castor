<script lang="ts">
  import { onMount } from 'svelte';
  import {
    accesibilidad, almacenamientoAccesibilidad, actualizarAccesibilidad,
    iniciarAccesibilidad, restablecerAccesibilidad,
  } from '$lib/estado/accesibilidad.svelte';
  import { TAMANIOS_TEXTO, type ModoColor } from '$lib/estado/accesibilidad';
  import IconoEstado from '$lib/shell/IconoEstado.svelte';

  onMount(iniciarAccesibilidad);
  const indice = $derived(TAMANIOS_TEXTO.findIndex(t => t === accesibilidad.texto));
  function escalar(paso: number) {
    const texto = TAMANIOS_TEXTO[indice + paso];
    if (texto !== undefined) actualizarAccesibilidad({ texto });
  }
</script>

<section class="accesibilidad" aria-labelledby="titulo-accesibilidad">
  <header><div><h2 id="titulo-accesibilidad">Accesibilidad</h2><p>Adapta la lectura, los colores y el movimiento de Quimera.</p></div><button class="b chico" onclick={restablecerAccesibilidad}>Restablecer accesibilidad</button></header>
  <div class="opcion">
    <div><label for="tamanio-texto">Tamaño del texto</label><p>Haz las letras más pequeñas o más grandes en toda la interfaz.</p></div>
    <div class="tamanio">
      <button class="b" aria-label="Reducir tamaño del texto" disabled={indice === 0} onclick={() => escalar(-1)}>A−</button>
      <select id="tamanio-texto" value={accesibilidad.texto} onchange={(e) => actualizarAccesibilidad({ texto: Number(e.currentTarget.value) })}>
        {#each TAMANIOS_TEXTO as porcentaje}<option value={porcentaje}>{porcentaje}%{porcentaje === 100 ? ' · Predeterminado' : ''}</option>{/each}
      </select>
      <button class="b" aria-label="Aumentar tamaño del texto" disabled={indice === TAMANIOS_TEXTO.length - 1} onclick={() => escalar(1)}>A+</button>
    </div>
  </div>
  <div class="opcion">
    <div><label for="colores-accesibles">Modo daltónico</label><p>Usa una paleta alternativa. Los estados mantienen sus nombres e iconos; las imágenes y capturas conservan sus colores.</p></div>
    <select id="colores-accesibles" value={accesibilidad.colores} onchange={(e) => actualizarAccesibilidad({ colores: e.currentTarget.value as ModoColor })}>
      <option value="normal">Colores estándar</option><option value="rojo-verde">Dificultad con rojo y verde</option><option value="azul-amarillo">Dificultad con azul y amarillo</option><option value="sin-color">Estados sin color</option>
    </select>
  </div>
  <div class="opcion movimiento">
    <div><label for="baja-estimulacion">Reducir movimiento y destellos</label><p>Modo de baja estimulación para sensibilidad al movimiento o a los destellos. Desactiva las animaciones de Quimera; las páginas externas mantienen sus propios ajustes. También se respeta el movimiento reducido del sistema.</p></div>
    <input id="baja-estimulacion" type="checkbox" role="switch" checked={accesibilidad.reducirMovimiento} onchange={(e) => actualizarAccesibilidad({ reducirMovimiento: e.currentTarget.checked })} />
  </div>
  <div class="muestra" aria-label="Vista previa de accesibilidad">
    <p>Así se verán los estados</p>
    <ul><li class="necesita"><IconoEstado estado="necesita" />Te necesita</li><li class="trabajando"><IconoEstado estado="trabajando" />Trabajando</li><li class="hecha"><IconoEstado estado="hecha" />Completada</li><li class="error"><IconoEstado estado="error" />Error</li><li class="dormida"><IconoEstado estado="dormida" />En pausa</li></ul>
  </div>
  <p class="guardado" role="status">{almacenamientoAccesibilidad.disponible ? 'Los cambios se guardan automáticamente en este dispositivo.' : 'Cambios aplicados a esta sesión. No se pudieron guardar en este dispositivo.'}</p>
</section>

<style>
  .accesibilidad { padding:24px; border:1px solid var(--linea); border-radius:11px; background:var(--panel); box-shadow:var(--sombra-tarjeta); min-width:0; }
  header { display:flex; align-items:flex-start; flex-wrap:wrap; justify-content:space-between; gap:16px; margin-bottom:8px; }
  h2 { margin:0 0 8px; font-size: 1.125rem; }
  p { margin:0; font-size: .8125rem; line-height:1.6; color:var(--txt2); max-width:65ch; }
  .opcion { display:flex; align-items:center; justify-content:space-between; flex-wrap:wrap; gap:16px 24px; padding:22px 0; border-bottom:1px solid var(--linea); }
  .opcion > div:first-child { flex:1 1 240px; }
  label { display:block; font-size: .875rem; font-weight:650; margin-bottom:6px; cursor:pointer; }
  select { max-width:100%; min-width:0; min-height:38px; font: inherit; color:var(--txt); border:1px solid var(--linea2); border-radius:8px; background:var(--campo); padding:8px 10px; }
  .tamanio { display:flex; align-items:center; flex-wrap:wrap; gap:8px; }
  .tamanio .b { min-width:42px; justify-content:center; }
  .movimiento input { width:24px; height:24px; flex:none; cursor:pointer; accent-color: var(--pri); }
  .muestra { padding:18px 0; }
  ul { display:flex; flex-wrap:wrap; gap:10px; list-style:none; margin:10px 0 0; padding:0; }
  li { display:flex; align-items:center; gap:7px; font-size: .8125rem; padding:8px 10px; border:1px solid var(--linea); border-radius:8px; }
  .necesita { color:var(--atn); } .trabajando { color:var(--ok); } .hecha { color:var(--txt2); } .error { color:var(--rojo); } .dormida { color:var(--txt3); }
  li.hecha :global(svg.estado.hecha) { color:inherit; }
  .guardado { font-size: .75rem; color:var(--txt3); }
  @media(max-width:720px) { .accesibilidad { padding:16px; } .opcion { gap:12px; } }
</style>
