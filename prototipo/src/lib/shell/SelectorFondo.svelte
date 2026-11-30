<script lang="ts">
  import { getContext, onMount } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { ASCII_INCORPORADOS, PARES, cuadrosAscii, validarImagen, type Fondo } from './fondos';
  import { fondo, estadoFondo, aplicarFondo, cargarImagenFondo, guardarImagenFondo, restaurarFondo } from './fondos.svelte';
  import { crearUrlsFondo, liberarUrlsFondo } from '$lib/modulos/escritorio/imagenesFondo';
  let borrador = $state<Fondo>({ ...fondo });
  let archivo = $state<Blob | null>(null);
  let fija = $state<Blob | null>(null);
  let vistaUrl = $state('');
  let vistaFija = $state('');
  let error = $state('');
  let cuadro = $state(0);
  let visible = $state(true);
  const ventanaVisible = getContext<() => boolean>('quimera:ventana-visible') ?? (() => true);
  const pausado = $derived(!visible || !ventanaVisible());
  const cuadros = $derived(cuadrosAscii(borrador.ascii));
  const imagen = $derived(archivo ? vistaUrl : estadoFondo.url);
  const imagenFija = $derived(archivo ? vistaFija : estadoFondo.quieto);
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
    let bitmap: ImageBitmap | undefined;
    try {
      let blob = await validarImagen(f);
      bitmap = await createImageBitmap(blob);
      if (bitmap.width * bitmap.height > 16_000_000) {
        if (blob.type === 'image/gif') { bitmap.close(); throw new Error('El GIF supera 16 megapíxeles.'); }
        // Una foto enorme se reduce a resolución de pantalla: se acepta sin cargar la memoria.
        const escala = Math.min(3840 / bitmap.width, 2400 / bitmap.height, Math.sqrt(16_000_000 / (bitmap.width * bitmap.height)));
        const reducido = document.createElement('canvas');
        reducido.width = Math.max(1, Math.round(bitmap.width * escala)); reducido.height = Math.max(1, Math.round(bitmap.height * escala));
        reducido.getContext('2d')?.drawImage(bitmap, 0, 0, reducido.width, reducido.height);
        const tipo = blob.type === 'image/jpeg' ? 'image/jpeg' : 'image/png';
        blob = await new Promise<Blob>((resolve, reject) => reducido.toBlob(b => b ? resolve(b) : reject(new Error('No se pudo reducir la imagen.')), tipo, .9));
      }
      let fotograma = blob;
      if (blob.type === 'image/gif') {
        const canvas = document.createElement('canvas');
        const escala = Math.min(1, 1920 / bitmap.width, 1080 / bitmap.height);
        canvas.width = Math.max(1, Math.round(bitmap.width * escala)); canvas.height = Math.max(1, Math.round(bitmap.height * escala));
        canvas.getContext('2d')?.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
        fotograma = await new Promise<Blob>((resolve, reject) => canvas.toBlob(b => b ? resolve(b) : reject(new Error('No se pudo congelar el GIF.')), 'image/png'));
      }
      liberarUrlsFondo(vistaUrl, vistaFija);
      archivo = blob; fija = fotograma;
      ({ url: vistaUrl, quieto: vistaFija } = crearUrlsFondo(blob, fotograma));
      borrador.tipo = 'imagen'; error = '';
    } catch (err) { error = String(err); }
    finally { bitmap?.close(); input.value = ''; }
  }
  async function aplicar() {
    try {
      if (borrador.tipo === 'imagen' && archivo && fija) { await guardarImagenFondo(archivo, fija); limpiarVista(); }
      else if (borrador.tipo === 'imagen' && !estadoFondo.url) throw new Error('Selecciona una imagen primero.');
      aplicarFondo(borrador);
      error = estadoFondo.error;
    } catch (e) { error = String(e); }
  }
  function limpiarVista() {
    liberarUrlsFondo(vistaUrl, vistaFija); vistaUrl = ''; vistaFija = '';
    archivo = null; fija = null;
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
      <img src={movimientoReducido() || pausado ? imagenFija : imagen} alt="" class:contener={borrador.ajuste === 'contener'} class:centrar={borrador.ajuste === 'centrar'} />
      <div class="velo" style:opacity={borrador.atenuacion / 100}></div>
    {:else if borrador.tipo === 'ascii'}<pre aria-hidden="true">{cuadros[movimientoReducido() ? 0 : cuadro % cuadros.length] ?? ''}</pre>{/if}
  </div>{/if}
  {#if error || estadoFondo.error}<p role="alert">{error || estadoFondo.error}</p>{/if}
  <div class="acciones"><button type="button" class="b primario" onclick={aplicar}>Aplicar fondo</button><button type="button" class="b" onclick={restaurar}>Restaurar predeterminado</button></div>
</section>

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
  .vista img { width:100%; height:100%; object-fit:cover; } .vista img.contener { object-fit:contain; } .vista img.centrar { object-fit:none; }
  .vista pre { position:absolute; inset:0; display:grid; place-content:center; margin:0; color:var(--txt); font:12px/1.1 var(--mono); text-align:center; white-space:pre; }
  :global(:root[data-theme='light']) .vista pre { color:var(--bg); }
  .velo { position:absolute; inset:0; background:var(--bg); pointer-events:none; }
  :global(:root[data-theme='light']) .velo, :global(:root[data-tema='claro']) .velo { display:none; }
  [role='alert'] { color:var(--rojo); }
  @media(max-width:720px) { .selector-fondo { padding:16px; } }
</style>
