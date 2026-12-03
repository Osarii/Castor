<script lang="ts">
  import { onMount } from 'svelte';
  import { crearPoster, formatearBytes, validarVideo, type VideoGuardado } from './modelo';
  import { guardarVideo } from './almacenamiento';
  import { actualizarVideoFondo, fijarVideoActivo, iniciarVideoFondo, quitarVideoFondo, videoFondo } from './estado.svelte';
  let movil = $state(false);
  let ocupado = $state(false);
  let error = $state('');

  onMount(() => {
    movil = /Android|iPhone|iPad|iPod/i.test(navigator.userAgent);
    void iniciarVideoFondo();
  });

  async function elegir(evento: Event) {
    const input = evento.currentTarget as HTMLInputElement;
    const archivo = input.files?.[0];
    if (!archivo) return;
    ocupado = true; error = '';
    let url = '';
    const video = document.createElement('video');
    video.muted = true; video.playsInline = true; video.preload = 'auto';
    try {
      const original = await validarVideo(archivo);
      url = URL.createObjectURL(original);
      const posterPromise = crearPoster(video);
      video.src = url; video.load();
      const poster = await posterPromise;
      const registro: VideoGuardado = { original, poster, nombre: archivo.name, bytes: archivo.size, tipo: original.type as VideoGuardado['tipo'] };
      await guardarVideo(registro);
      actualizarVideoFondo(registro);
      error = '';
    } catch (e) { error = e instanceof Error ? e.message : 'No se pudo preparar el video.'; }
    finally {
      video.pause(); video.removeAttribute('src'); video.load();
      if (url) URL.revokeObjectURL(url);
      input.value = ''; ocupado = false;
    }
  }

  async function activar(evento: Event) {
    const activo = (evento.currentTarget as HTMLInputElement).checked;
    try { await fijarVideoActivo(activo); error = ''; }
    catch (e) { error = e instanceof Error ? e.message : 'No se pudo activar el video.'; }
  }

  async function eliminar() {
    ocupado = true; error = '';
    try { await quitarVideoFondo(); }
    catch (e) { error = e instanceof Error ? e.message : 'No se pudo quitar el video.'; }
    finally { ocupado = false; }
  }
</script>

<section class="selector-video" aria-labelledby="titulo-video">
  <h3 id="titulo-video">Video de fondo local</h3>
  <p>Elige un MP4 o WebM de hasta 100 MiB. El archivo y su miniatura se guardan solo en este dispositivo.</p>
  {#if movil}
    <p class="aviso">Los fondos de video están desactivados en móvil para evitar reproducción no compatible o consumo innecesario.</p>
  {:else}
    <label class="elegir">{videoFondo.registro ? 'Reemplazar video' : 'Elegir video'}
      <input type="file" accept="video/mp4,video/webm,.mp4,.webm" disabled={ocupado} onchange={elegir} />
    </label>
    {#if videoFondo.registro}
      <div class="detalle">
        {#if videoFondo.posterUrl}<img src={videoFondo.posterUrl} alt="Miniatura del video elegido" />{/if}
        <div><strong>{videoFondo.registro.nombre}</strong><span>{formatearBytes(videoFondo.registro.bytes)}</span></div>
        <button type="button" class="b" disabled={ocupado} onclick={eliminar}>Eliminar video</button>
      </div>
      <label class="activar"><input type="checkbox" checked={videoFondo.activo} disabled={ocupado || videoFondo.cargando} onchange={activar} /> Usar como fondo</label>
    {:else if videoFondo.cargando}<p role="status">Buscando un video guardado…</p>{:else}<p role="status">No hay ningún video guardado.</p>{/if}
  {/if}
  {#if error || videoFondo.error}<p class="error" role="alert">{error || videoFondo.error}</p>{/if}
</section>

<style>
  .selector-video{display:grid;gap:10px;padding:16px;border:1px solid var(--linea);border-radius:11px;background:var(--panel)}
  h3,p{margin:0}h3{font-size:.95rem}p{color:var(--txt2);font-size:var(--f-sec);line-height:1.5}
  .elegir{display:flex;align-items:center;justify-content:center;min-height:40px;padding:8px 12px;border:1px solid var(--linea2);border-radius:8px;background:var(--campo);color:var(--txt);cursor:pointer;font-size:var(--f-sec)}
  .elegir input{position:absolute;width:1px;height:1px;opacity:0}.elegir:focus-within{outline:2px solid var(--focus-line);outline-offset:2px}
  .detalle{display:flex;align-items:center;gap:10px;min-width:0}.detalle img{width:96px;height:56px;object-fit:cover;border-radius:7px;border:1px solid var(--linea2)}.detalle div{display:grid;gap:3px;min-width:0;flex:1}.detalle strong{overflow:hidden;text-overflow:ellipsis}.detalle span{font-size:var(--f-sec);color:var(--txt2)}
  .activar{display:flex;align-items:center;gap:8px}.activar input{width:16px;height:16px}.error{color:var(--rojo)}.aviso{padding:9px;border-radius:7px;background:var(--atnf);color:var(--txt)}
</style>
