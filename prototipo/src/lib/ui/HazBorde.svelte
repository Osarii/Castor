<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { onMount } from 'svelte';
  import { estiloHaz, type EstadoHaz } from './hazBordeModelo';
  import { giroContinuo } from './movimiento';

  let { estado, tamano = 50, duracion, grosor = 1, inverso = false, desfase = 0, pausado = false }: {
    estado: EstadoHaz; tamano?: number; duracion?: number; grosor?: number;
    inverso?: boolean; desfase?: number; pausado?: boolean;
  } = $props();

  const estilo = $derived(estiloHaz(estado));
  const segundos = $derived(estilo?.duracion ? duracion ?? estilo.duracion : 0);
  let reducidoSistema = $state(false);
  const quieto = $derived(reducidoSistema || movimientoReducido() || segundos <= 0);
  let arco = $state<HTMLSpanElement>();
  let enPantalla = $state(false);
  let ventanaVisible = $state(false);
  let giro = $state.raw<Animation>();

  onMount(() => {
    const consulta = matchMedia('(prefers-reduced-motion: reduce)');
    const leer = () => { reducidoSistema = consulta.matches; };
    leer();
    consulta.addEventListener('change', leer);
    return () => consulta.removeEventListener('change', leer);
  });

  $effect(() => {
    if (!arco) return;
    enPantalla = false;
    const observador = new IntersectionObserver(([entrada]) => { enPantalla = entrada.isIntersecting; });
    observador.observe(arco.parentElement!);
    const leer = () => { ventanaVisible = !document.hidden; };
    leer();
    document.addEventListener('visibilitychange', leer);
    return () => {
      observador.disconnect();
      document.removeEventListener('visibilitychange', leer);
    };
  });

  $effect(() => {
    if (!arco || quieto) return;
    const animacion = giroContinuo(arco, segundos, inverso, desfase);
    giro = animacion;
    return () => {
      giro = undefined;
      animacion?.cancel();
    };
  });

  $effect(() => {
    if (!giro) return;
    if (enPantalla && ventanaVisible && !pausado) giro.play();
    else giro.pause();
  });
</script>

{#if estilo}
  <span class="haz" class:quieto aria-hidden="true" style:--grosor={`${grosor}px`} style:--color={estilo.color}
    style:--luz={estado === 'necesita' ? 'var(--haz-coral)' : 'var(--haz-luz)'} style:--arco={`${tamano * .55}deg`}>
    {#if !quieto}<span class="arco" bind:this={arco}></span>{/if}
  </span>
{/if}

<style>
  .haz {
    --haz-coral: var(--traza-en-curso);
    --haz-luz: color-mix(in srgb, var(--color) 78%, var(--blanco-tecnico));
    position:absolute; inset:-1px; border-radius:inherit; border:var(--grosor) solid transparent;
    pointer-events:none; container-type:size;
    mask:linear-gradient(var(--mascara-opaca), var(--mascara-opaca)) padding-box, linear-gradient(var(--mascara-opaca), var(--mascara-opaca)) border-box;
    mask-composite:exclude;
  }
  .quieto { background:var(--color) border-box; }
  :global(html[data-daltonismo='sin-color']) .haz { --haz-coral:var(--haz-luz); }
  .arco {
    position:absolute; top:50%; left:50%; translate:-50% -50%; width:150cqmax; aspect-ratio:1;
    background:conic-gradient(var(--color), var(--luz) calc(var(--arco) * .23), transparent var(--arco), transparent 358deg, var(--color));
  }
</style>
