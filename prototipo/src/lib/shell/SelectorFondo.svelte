<script lang="ts">
  import { getContext, onMount } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { ASCII_INCORPORADOS, PARES, cuadrosAscii, validarImagen, type Fondo } from './fondos';
  import { fondo, estadoFondo, aplicarFondo, cargarImagenFondo, guardarImagenFondo, restaurarFondo } from './fondos.svelte';
  import { crearUrlsFondo, liberarUrlsFondo } from '$lib/modulos/escritorio/imagenesFondo';
  import ImagenFondo from '$lib/modulos/escritorio/ImagenFondo.svelte';
  import { prepararImagen } from '$lib/modulos/escritorio/fondoImagenPreparacion';
  import type { ImagenGuardada } from '$lib/modulos/escritorio/fondoImagenModelo';
  import SelectorFondoVideo from '$lib/modulos/fondo-video/SelectorFondoVideo.svelte';
  let preparada: ImagenGuardada | null = null;
  let borrador = $state<Fondo>({ ...fondo });
  let archivo = $state<Blob | null>(null);
  let vistaUrl = $state('');
  let vistaFija = $state('');
  let vistaOriginal = $state('');
  let error = $state('');
  let cuadro = $state(0);
  let visible = $state(true);
  const ventanaVisible = getContext<() => boolean>('quimera:ventana-visible') ?? (() => true);
  const pausado = $derived(!visible || !ventanaVisible());
  const cuadros = $derived(cuadrosAscii(borrador.ascii));
  const imagen = $derived(archivo ? vistaUrl : vistaOriginal || estadoFondo.url);
  const imagenFija = $derived(archivo ? vistaFija : vistaOriginal || estadoFondo.quieto);
  $effect(() => {
    const registro = estadoFondo.registro;
    if (!archivo && registro?.reducida && borrador.ajuste === 'centrar' && fondo.ajuste !== 'centrar') {
      const url = URL.createObjectURL(registro.imagen);
      vistaOriginal = url;
      return () => { URL.revokeObjectURL(url); vistaOriginal = ''; };
    }
  });
  onMount(() => {
    if (!estadoFondo.url) void cargarImagenFondo();
    const actualizar = () => visible = !document.hidden;
    actualizar();
    document.addEventListener('visibilitychange', actualizar);
    return () => { document.removeEventListener('visibilitychange', actualizar); limpiarVista(); };
  });
  $effect(() => {
    if (borrador.tipo !== 'ascii' || cuadros.length < 2 || pausado || movimientoReducido()) return;
    const reloj = setInterval(() => cuadro = (cuadro + 1) % cuadros.length, 350);
    return () => clearInterval(reloj);
  });
  async function elegir(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const f = input.files?.[0];
    if (!f) return;
    try {
      preparada = await prepararImagen(await validarImagen(f));
      const blob = preparada.imagen, fotograma = preparada.fija;
      liberarUrlsFondo(vistaUrl, vistaFija);
      archivo = blob;
      ({ url: vistaUrl, quieto: vistaFija } = crearUrlsFondo(blob, fotograma));
      borrador.tipo = 'imagen'; error = '';
    } catch (err) { error = String(err); }
    finally { input.value = ''; }
  }
  async function aplicar() {
    try {
      if (borrador.tipo === 'imagen' && archivo && preparada) { await guardarImagenFondo(preparada); limpiarVista(); }
      else if (borrador.tipo === 'imagen' && !estadoFondo.url) throw new Error('Selecciona una imagen primero.');
      aplicarFondo(borrador);
      error = estadoFondo.error;
    } catch (e) { error = String(e); }
  }
  function limpiarVista() {
    liberarUrlsFondo(vistaUrl, vistaFija); vistaUrl = ''; vistaFija = '';
    archivo = null; preparada = null;
  }
  function restaurar() {
    restaurarFondo(); limpiarVista(); borrador = { ...fondo }; error = estadoFondo.error;
  }
</script>

<section class="selector-fondo" aria-labelledby="titulo-fondo">
  <h2 id="titulo-fondo">Fondo del escritorio</h2>
  <p>Elige un par de colores para ambos temas, una imagen local o arte ASCII. La imagen permanece en este dispositivo.</p>
  <div class="tipos" role="group" aria-label="Tipo de fondo">
    {#each [['predeterminado','Predeterminado'],['color','Color sólido'],['imagen','Imagen o GIF'],['ascii','ASCII']] as opcion}
      <button type="button" class:activo={borrador.tipo === opcion[0]} onclick={() => borrador.tipo = opcion[0] as Fondo['tipo']}>{opcion[1]}</button>
    {/each}
  </div>
  {#if borrador.tipo === 'color'}
    <div class="colores" role="group" aria-label="Pares de colores">
      {#each PARES as par}
        <button type="button" class:activo={borrador.color === par.id} aria-label={`Fondo ${par.nombre}`} aria-pressed={borrador.color === par.id} onclick={() => borrador.color = par.id}>
          <span class="muestras" aria-hidden="true"><i style:background={`var(--fondo-claro-${par.id})`}></i><i style:background={`var(--fondo-oscuro-${par.id})`}></i></span><span>{par.nombre}</span>
        </button>
      {/each}
    </div>
  {:else if borrador.tipo === 'imagen'}
    <label>Elegir imagen o GIF <input type="file" accept="image/png,image/jpeg,image/webp,image/gif" onchange={elegir} /></label>
    <label>Ajuste <select bind:value={borrador.ajuste}><option value="cubrir">Cubrir</option><option value="contener">Contener</option><option value="centrar">Centrar</option></select></label>
    <label>Atenuación: {borrador.atenuacion}% (solo modo oscuro) <input type="range" min="0" max="80" step="5" bind:value={borrador.atenuacion} /></label>
  {:else if borrador.tipo === 'ascii'}
    <div class="tipos" role="group" aria-label="Arte incorporado">
      {#each ASCII_INCORPORADOS as arte}<button type="button" onclick={() => { borrador.ascii = arte.cuadros.join('\n---\n'); cuadro = 0; }}>{arte.nombre}</button>{/each}
    </div>
    <label>Tu arte ASCII. Separa cuadros con una línea de tres guiones.
      <textarea rows="6" maxlength="20000" bind:value={borrador.ascii} spellcheck="false"></textarea>
    </label>
  {/if}
  {#if borrador.tipo === 'color'}
    <div class="vistas-par" aria-label="Vista previa en ambos temas">
      <div style:background={`var(--fondo-claro-${borrador.color})`}><span>Claro</span></div>
      <div style:background={`var(--fondo-oscuro-${borrador.color})`}><span>Oscuro</span></div>
    </div>
  {:else}<div class="vista" aria-label="Vista previa del fondo">
    {#if borrador.tipo === 'imagen' && imagen}
      <ImagenFondo url={movimientoReducido() || pausado ? imagenFija : imagen} ajuste={borrador.ajuste} atenuacion={borrador.atenuacion} />
    {:else if borrador.tipo === 'ascii'}<pre aria-hidden="true">{cuadros[movimientoReducido() ? 0 : cuadro % cuadros.length] ?? ''}</pre>{/if}
  </div>{/if}
  {#if error || estadoFondo.error}<p role="alert">{error || estadoFondo.error}</p>{/if}
  <div class="acciones"><button type="button" class="b primario" onclick={aplicar}>Aplicar fondo</button><button type="button" class="b" onclick={restaurar}>Restaurar predeterminado</button></div>
</section>
<SelectorFondoVideo />

<style>
  .selector-fondo { display:grid; gap:14px; padding:24px; border:1px solid var(--linea); border-radius:11px; background:var(--panel); box-shadow:var(--sombra-tarjeta); }
  h2,p { margin:0; } h2 { font-size:1rem; } p { color:var(--txt2); }
  .tipos,.colores,.acciones { display:flex; flex-wrap:wrap; gap:8px; }
  .tipos button,.acciones button { padding:7px 11px; border:1px solid var(--linea2); border-radius:8px; background:var(--campo); color:var(--txt); }
  .tipos button.activo { border-color:var(--focus-line); background:var(--sel); }
  .colores button { display:grid; gap:4px; justify-items:center; min-width:72px; padding:5px; border:2px solid var(--linea2); border-radius:9px; background:var(--campo); font-size:var(--f-sec); }
  .colores button.activo { outline:3px solid var(--focus-line); outline-offset:2px; }
  .muestras { display:flex; width:58px; height:32px; overflow:hidden; border-radius:5px; border:1px solid var(--linea2); }
  .muestras i { flex:1; }
  .vistas-par { display:grid; grid-template-columns:1fr 1fr; gap:8px; }
  .vistas-par > div { display:flex; align-items:end; height:112px; padding:8px; border:1px solid var(--linea2); border-radius:10px; }
  .vistas-par span { padding:3px 7px; border-radius:6px; background:var(--panel); color:var(--txt); font-size:var(--f-sec); box-shadow:var(--sombra-tarjeta); }
  label { display:grid; gap:7px; color:var(--txt); } select,textarea { padding:8px; border:1px solid var(--linea2); border-radius:8px; background:var(--campo); color:var(--txt); }
  textarea { width:100%; font-family:var(--mono); resize:vertical; }
  .vista { position:relative; height:150px; overflow:hidden; border:1px solid var(--linea2); border-radius:10px; }
  .vista pre { position:absolute; inset:0; display:grid; place-content:center; margin:0; color:var(--txt); font:12px/1.1 var(--mono); text-align:center; white-space:pre; }
  :global(:root[data-theme='light']) .vista pre { color:var(--bg); }
  [role='alert'] { color:var(--rojo); }
  @media(max-width:720px) { .selector-fondo { padding:16px; } }
</style>
