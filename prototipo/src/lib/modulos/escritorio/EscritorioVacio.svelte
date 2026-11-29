<script lang="ts">
  import { tick } from 'svelte';
  import { nav, proyectos, irSeccion } from '$lib/estado';
  import { mostrarPrincipal } from '$lib/shell/escritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  let tarea = $state(false), fondo = $state(false);
  let origen: HTMLButtonElement;
  async function abrirProyectos() {
    mostrarPrincipal(); irSeccion('proyectos');
    if (window.matchMedia('(max-width: 720px)').matches) nav.menuMovil = true; else nav.arbolVisible = true;
    await tick(); document.querySelector<HTMLButtonElement>('[data-recorrido="arbol"] .nombre, [aria-label="Añadir proyecto"]')?.focus();
  }
  async function abrirPaneles() {
    await tick(); document.querySelector<HTMLButtonElement>('.anadir-panel')?.click();
  }
</script>

<section class="escritorio-vacio" aria-labelledby="escritorio-titulo">
  <div class="emblema"><Logo /></div>
  <h1 id="escritorio-titulo">Tu espacio para construir</h1>
  <p>Un proyecto, una tarea y tus herramientas.<br />Retoma el trabajo o prepara lo siguiente.</p>
  <div class="acciones">
    <button class="principal" onclick={abrirProyectos}><Icono nombre="maletin" />Abrir proyecto</button>
    <button bind:this={origen} disabled={!proyectos.lista.length} title={!proyectos.lista.length ? 'Primero abre o crea un proyecto' : 'Crear una tarea en pausa'} onclick={() => tarea = true}><Icono nombre="mas" />Nueva tarea</button>
    <button onclick={abrirPaneles}><Icono nombre="ventanas" />Añadir panel</button>
  </div>
  <div class="secundarias"><button onclick={mostrarPrincipal}>Recuperar área de trabajo</button><button onclick={() => fondo = !fondo} aria-expanded={fondo}>Cambiar fondo</button></div>
  {#if fondo}<div class="selector">{#await import('$lib/shell/SelectorFondo.svelte') then modulo}<modulo.default />{/await}</div>{/if}
  {#if tarea}
    {#await import('$lib/layout/NuevaTarea.svelte') then modulo}<modulo.default abierto proyectoInicial={nav.proyecto ?? ''} alCerrar={() => { tarea = false; void tick().then(() => origen?.focus()); }} />{/await}
  {/if}
</section>

<style>
  .escritorio-vacio{position:absolute;inset:0;width:min(100%,38rem);height:fit-content;max-height:100%;overflow:auto;margin:auto;padding:clamp(16px,3vw,40px);border:1px solid var(--linea2);border-radius:var(--r-lg);background:var(--glass-reflejo,none),var(--barra-cristal);box-shadow:var(--sombra-ventana);color:var(--txt);text-align:center}
  .emblema{display:grid;place-items:center;width:4rem;height:4rem;margin:0 auto 20px;border-radius:16px;background:var(--campo);border:1px solid var(--linea2)}.emblema :global(.logo){width:2.75rem;height:2.75rem}
  h1{margin:0;font-size:clamp(1.5rem,2.5vw,2rem);line-height:1.15;letter-spacing:-.025em;text-wrap:balance}
  p{margin:16px auto 24px;color:var(--txt2);font-size:var(--f-base);line-height:1.6;text-wrap:balance}
  .acciones,.secundarias{display:flex;flex-wrap:wrap;justify-content:center;gap:8px}.secundarias{margin-top:20px;padding-top:16px;border-top:1px solid var(--linea)}
  button{display:flex;align-items:center;justify-content:center;gap:8px;min-height:2.75rem;max-width:100%;padding:10px 14px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--panel);color:var(--txt);font-size:var(--f-sec);overflow-wrap:anywhere}
  button :global(.ic){flex:none}.principal{background:var(--pri);color:var(--sobre-pri);border-color:var(--pri)}.secundarias button{border:0;background:transparent;color:var(--txt2);padding:6px 10px}
  button:hover:not(:disabled){box-shadow:inset 0 0 0 1px var(--focus-line)}button:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}button:disabled{color:var(--txt2);cursor:default}
  .selector{margin-top:16px;text-align:left}
</style>
