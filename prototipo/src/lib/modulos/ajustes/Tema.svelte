<script lang="ts">
  import { onMount } from 'svelte';
  import { elegirTema, tema, type PreferenciaTema } from '$lib/estado/tema.svelte';
  import { CLAVE_TRANSLUCIDEZ, enEscritorio, esMac, guardarLocal, leerLocal } from '$lib/shell/escritorio.svelte';
  import CentroNotificaciones from '$lib/ui/notificaciones/CentroNotificaciones.svelte';
  import { estiloUiNuevo, iniciarEstiloUiNuevo, fijarEstiloUiNuevo } from '$lib/ui/estiloNuevo.svelte';
  import { notificar } from '$lib/ui/notificaciones/estado.svelte';
  import PantallaAjuste from './PantallaAjuste.svelte';
  import LineaAjuste from './LineaAjuste.svelte';

  const id = $props.id();
  const opciones: readonly (readonly [PreferenciaTema, string])[] = [['light', 'Claro'], ['dark', 'Oscuro'], ['system', 'Según el sistema']];
  let translucidez = $state(leerLocal(CLAVE_TRANSLUCIDEZ) !== 'false');
  let avisosDemo = $state(false);
  let grupo = $state<HTMLElement>();
  onMount(iniciarEstiloUiNuevo);

  function mover(e: KeyboardEvent) {
    const paso = ['ArrowRight', 'ArrowDown'].includes(e.key) ? 1 : ['ArrowLeft', 'ArrowUp'].includes(e.key) ? -1 : 0;
    if (!paso) return;
    e.preventDefault();
    const i = (opciones.findIndex(([t]) => t === tema.preferencia) + paso + opciones.length) % opciones.length;
    elegirTema(opciones[i][0]);
    grupo?.querySelectorAll('button')[i].focus();
  }
  function cambiarTranslucidez(e: Event & { currentTarget: HTMLInputElement }) {
    translucidez = e.currentTarget.checked;
    guardarLocal(CLAVE_TRANSLUCIDEZ, String(translucidez));
    document.documentElement.toggleAttribute('data-translucida', translucidez);
  }
</script>

{#snippet ventana(clase: string, recorte = '')}
  <g class={clase} clip-path={recorte || undefined}>
    <rect class="fondo" width="240" height="150" /><rect class="lado" width="54" height="150" />
    <path class="raya" d="M12 34h30M12 48h22M12 62h27M12 76h18" />
    <path class="titulo" d="M138 52h72M138 68h50" /><path class="raya" d="M138 88h64M138 100h44" />
    <polygon class="figura" points="118,75 106,95.8 82,95.8 70,75 82,54.2 106,54.2" />
  </g>
{/snippet}

{#snippet dibujo(ancho: number)}
  <div class="temas" class:chico={ancho < 480} role="radiogroup" tabindex="-1" aria-label="Tema" bind:this={grupo} onkeydown={mover}>
    {#each opciones as [t, nombre] (t)}
      <button type="button" role="radio" aria-checked={tema.preferencia === t} tabindex={tema.preferencia === t ? 0 : -1} onclick={() => elegirTema(t)}>
        <svg viewBox="0 0 240 150" aria-hidden="true">
          {#if t === 'system'}
            <clipPath id={`${id}-a`}><path d="M0 0H146L94 150H0Z" /></clipPath><clipPath id={`${id}-b`}><path d="M146 0H240V150H94Z" /></clipPath>
            {@render ventana('aj-claro', `url(#${id}-a)`)}{@render ventana('aj-oscuro', `url(#${id}-b)`)}
          {:else}{@render ventana(t === 'light' ? 'aj-claro' : 'aj-oscuro')}{/if}
        </svg>
        <strong>{nombre}</strong>
      </button>
    {/each}
  </div>
{/snippet}

<PantallaAjuste {dibujo} encabezado="Tema" estado={opciones.find(([t]) => t === tema.preferencia)?.[1]}
  titulo={tema.preferencia === 'system' ? 'Sigue a tu compu' : tema.preferencia === 'dark' ? 'Tema oscuro' : 'Tema claro'}
  detalle={tema.preferencia === 'system' ? `Ahora está en ${tema.actual === 'dark' ? 'oscuro' : 'claro'}.` : 'No cambia aunque cambie el del sistema.'}>
  {#if esMac && enEscritorio}
    <LineaAjuste titulo="Usar translucidez" detalle="Deja ver un poco lo que hay detrás de la ventana.">
      {#snippet control(cid, ayuda)}<input id={cid} aria-describedby={ayuda} class="aj-int" type="checkbox" role="switch" checked={translucidez} onchange={cambiarTranslucidez} />{/snippet}
    </LineaAjuste>
  {/if}
  <LineaAjuste titulo="Estilo visual adicional" detalle="Sombras y estados en los controles compatibles.">
    {#snippet control(cid, ayuda)}<input id={cid} aria-describedby={ayuda} class="aj-int" type="checkbox" role="switch" checked={estiloUiNuevo.activo} onchange={e => fijarEstiloUiNuevo(e.currentTarget.checked)} />{/snippet}
  </LineaAjuste>
  <LineaAjuste titulo="Notificaciones" detalle="Las que salen dentro de Quimera. Se apilan y se pueden cerrar.">
    {#snippet control(cid, ayuda)}<button id={cid} aria-describedby={ayuda} type="button" class="aj-b" onclick={() => { avisosDemo = true; notificar('informacion', 'Las notificaciones nuevas se apilan y se pueden cerrar.', 3500); }}>Ver una</button>{/snippet}
  </LineaAjuste>
  {#if avisosDemo}<CentroNotificaciones />{/if}
</PantallaAjuste>

<style>
  .temas { display:grid; grid-template-columns:repeat(3,minmax(0,1fr)); gap:clamp(12px,3cqi,28px); }
  .temas.chico { grid-template-columns:minmax(0,1fr) minmax(0,1fr); }
  button { display:block; height:auto; min-width:0; padding:0; border-radius:0; text-align:start; font:400 16px/1.4 var(--sans); color:var(--txt2); }
  svg { display:block; width:100%; height:auto; clip-path:polygon(0 0,100% 0,100% calc(100% - 16px),calc(100% - 10px) 100%,0 100%); }
  strong { display:inline-block; margin-top:12px; padding-bottom:4px; border-bottom:3px solid transparent; font-weight:600; }
  button:hover strong { border-color:var(--aj-hilo); }
  button[aria-checked='true'] strong { border-color:var(--hoy-titulo); color:var(--txt); }
  button:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:5px; }
  .fondo { fill:var(--m-fondo); } .lado { fill:var(--m-lado); }
  .raya { fill:none; stroke:var(--m-raya); stroke-width:5; } .titulo { fill:none; stroke:var(--m-titulo); stroke-width:8; }
  .figura { fill:none; stroke:var(--m-figura); stroke-width:9; }
</style>
