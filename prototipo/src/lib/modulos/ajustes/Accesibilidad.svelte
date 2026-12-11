<script lang="ts">
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import FilaAjuste from './FilaAjuste.svelte';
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

<div class="resumen-accesibilidad">
  <TarjetaMetrica etiqueta="Tamaño del texto" valor={accesibilidad.texto + ' %'} />
  <TarjetaMetrica etiqueta="Colores" valor={accesibilidad.colores === 'normal' ? 'Estándar' : 'Modo daltónico'} />
  <TarjetaMetrica etiqueta="Movimiento reducido" valor={accesibilidad.reducirMovimiento ? 'Activado' : 'Desactivado'} />
</div>
<Tarjeta titulo="Lectura y movimiento">
  <FilaAjuste titulo="Tamaño del texto">
    {#snippet control(id)}
      <div class="tamanio">
        <button class="b" aria-label="Reducir tamaño del texto" disabled={indice === 0} onclick={() => escalar(-1)}>A−</button>
        <select {id} value={accesibilidad.texto} onchange={(e) => actualizarAccesibilidad({ texto: Number(e.currentTarget.value) })}>
          {#each TAMANIOS_TEXTO as porcentaje}<option value={porcentaje}>{porcentaje}%{porcentaje === 100 ? ' · Predeterminado' : ''}</option>{/each}
        </select>
        <button class="b" aria-label="Aumentar tamaño del texto" disabled={indice === TAMANIOS_TEXTO.length - 1} onclick={() => escalar(1)}>A+</button>
      </div>
    {/snippet}
  </FilaAjuste>
  <FilaAjuste titulo="Modo daltónico">
    {#snippet control(id)}
      <select {id} value={accesibilidad.colores} onchange={(e) => actualizarAccesibilidad({ colores: e.currentTarget.value as ModoColor })}>
        <option value="normal">Colores estándar</option><option value="rojo-verde">Dificultad con rojo y verde</option><option value="azul-amarillo">Dificultad con azul y amarillo</option><option value="sin-color">Estados sin color</option>
      </select>
    {/snippet}
  </FilaAjuste>
  <FilaAjuste titulo="Reducir movimiento y destellos">
    {#snippet control(id)}
      <input {id} type="checkbox" role="switch" checked={accesibilidad.reducirMovimiento} onchange={(e) => actualizarAccesibilidad({ reducirMovimiento: e.currentTarget.checked })} />
    {/snippet}
  </FilaAjuste>
  <button class="control-vista" onclick={restablecerAccesibilidad}>Restablecer accesibilidad</button>
  <p class="guardado" role="status">{almacenamientoAccesibilidad.disponible ? 'Los cambios se guardan en este dispositivo.' : 'Cambios aplicados a esta sesión. No se pudieron guardar en este dispositivo.'}</p>
</Tarjeta>
<Tarjeta titulo="Vista previa de estados">
  <div class="muestra" aria-label="Vista previa de accesibilidad">
    <ul><li class="necesita"><IconoEstado estado="necesita" />Te necesita</li><li class="trabajando"><IconoEstado estado="trabajando" />Trabajando</li><li class="hecha"><IconoEstado estado="hecha" />Completada</li><li class="error"><IconoEstado estado="error" />Error</li><li class="dormida"><IconoEstado estado="dormida" />En pausa</li></ul>
  </div>
</Tarjeta>
<ComoFunciona><p>Los estados conservan sus íconos y nombres. Las imágenes conservan sus colores. Quimera también respeta el movimiento reducido del sistema.</p></ComoFunciona>

<style>
  .resumen-accesibilidad { display:grid; gap:12px; grid-template-columns:repeat(auto-fit,minmax(min(100%, 155px),1fr)); }
  p { margin:0; font-size: .8125rem; line-height:1.6; color:var(--txt2); max-width:65ch; }
  select { max-width:100%; min-width:0; min-height:30px; font: inherit; color:var(--txt); border:1px solid var(--linea2); border-radius:8px; background:var(--campo); padding:4px 6px; }
  .tamanio { display:flex; align-items:center; flex-wrap:wrap; gap:8px; }
  .tamanio .b { min-width:42px; justify-content:center; }
  input { width:24px; height:24px; flex:none; cursor:default; accent-color: var(--pri); }
  .muestra { padding:8px 0; }
  ul { display:flex; flex-wrap:wrap; gap:10px; list-style:none; margin:10px 0 0; padding:0; }
  li { display:flex; align-items:center; gap:7px; font-size: .8125rem; padding:4px 6px; border:1px solid var(--linea); border-radius:8px; }
  .necesita { color:var(--atn); } .trabajando { color:var(--traza-en-curso); } .hecha { color:var(--txt2); } .error { color:var(--rojo); } .dormida { color:var(--txt3); }
  li.hecha :global(svg.estado.hecha) { color:inherit; }
  .guardado { font-size: .75rem; color:var(--txt3); }
</style>
