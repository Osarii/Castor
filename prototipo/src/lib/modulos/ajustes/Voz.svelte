<script lang="ts">
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import FilaAjuste from './FilaAjuste.svelte';
  import { guardarModeloVoz, modeloVozGuardado, vozEstado } from '$lib/ui/voz/servicioVoz';
  import type { ModeloVoz } from '$lib/ui/voz/dictadoModelo';

  let modelo = $state(modeloVozGuardado());
  let estado = $state<Awaited<ReturnType<typeof vozEstado>>>();
  let errorLectura = $state(''), errorGuardado = $state('');
  let revision = $state(0);
  $effect(() => {
    const consulta = modelo;
    revision;
    let vigente = true;
    estado = undefined;
    errorLectura = '';
    void vozEstado(consulta).then(valor => { if (vigente) estado = valor; })
      .catch(() => { if (vigente) errorLectura = 'No se pudo leer el estado del modelo local.'; });
    return () => { vigente = false; };
  });

  function cambiar(evento: Event & { currentTarget: HTMLSelectElement }) {
    const elegido = evento.currentTarget.value as ModeloVoz;
    try {
      guardarModeloVoz(elegido);
      modelo = elegido;
      errorGuardado = '';
    } catch {
      evento.currentTarget.value = modelo;
      errorGuardado = 'No se pudo guardar el ajuste de voz en este equipo.';
    }
  }
</script>

<Tarjeta titulo="Dictado local">
  <FilaAjuste titulo="Modelo de transcripción" descripcion="Ambos modelos reconocen español en este equipo.">
    {#snippet control(id, ayuda)}
      <select {id} aria-describedby={ayuda} class="control-vista" value={modelo} onchange={cambiar}>
        <option value="preciso">Preciso · 190 MB</option>
        <option value="rapido">Rápido · 60 MB</option>
      </select>
    {/snippet}
  </FilaAjuste>
  {#if estado}
    <p role="status">{estado.instalado ? 'Modelo activo instalado.' : 'Quimera ofrecerá descargar el modelo cuando uses el micrófono.'}</p>
  {:else if errorLectura}
    <p role="alert">{errorLectura} <button class="control-vista" onclick={() => revision++}>Reintentar</button></p>
  {:else}
    <p role="status">Consultando el modelo activo…</p>
  {/if}
  {#if errorGuardado}<p role="alert">{errorGuardado}</p>{/if}
</Tarjeta>
<ComoFunciona>
  <p>Dicta hasta 60 segundos desde Conversar o Coordinar. Puedes editar el texto en el borrador antes de enviarlo.</p>
</ComoFunciona>

<style>
  p { margin:0; color:var(--txt2); font-size:var(--f-sec); }
  p[role='alert'] { color:var(--rojo); }
</style>
