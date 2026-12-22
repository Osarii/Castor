<script lang="ts">
  import { onMount } from 'svelte';
  import '@fontsource-variable/bricolage-grotesque';
  import '@fontsource/jetbrains-mono';
  import { dividirTexto, linea, mezclarTexto, pasos, revelarTexto } from '../../src/lib/ui/movimiento';
  import { prepararTrazo } from '../../src/lib/ui/movimiento/trazo';
  import {
    alEntrar, desvelar, estirarPorVelocidad, fondoPorSeccion, inclinar, magnetico, marquesina, paralaje,
    seccionHorizontal, seguirPuntero, tarjetasApiladas, viajarDesde, vincularScroll,
  } from '../../src/lib/ui/movimiento/escena';

  const proyectos = [
    { nombre: 'Quimera', tipo: 'Escritorio', tono: 'cobre' },
    { nombre: 'Cenit', tipo: 'Aplicación', tono: 'azul' },
    { nombre: 'Radar wifi', tipo: 'Herramienta', tono: 'musgo' },
    { nombre: 'Tutor de inglés', tipo: 'Voz', tono: 'arena' },
  ];
  const capas = ['Idea', 'Diseño', 'Código', 'Entrega'];
  let abierto = $state<(typeof proyectos)[number] | undefined>();
  let origen: DOMRect | undefined;
  let ultimo: HTMLElement | undefined;

  function abrir(evento: MouseEvent, proyecto: (typeof proyectos)[number]) {
    ultimo = evento.currentTarget as HTMLElement;
    origen = ultimo.querySelector('.lamina')!.getBoundingClientRect();
    abierto = proyecto;
  }
  function cerrar() { abierto = undefined; ultimo?.focus({ preventScroll: true }); }
  function llegada(el: HTMLElement) {
    if (origen) viajarDesde(el, origen, { radioInicial: 18 });
  }
  function titulo(el: HTMLElement) {
    const t = revelarTexto(el, { por: 'letras', esperar: true });
    const reloj = setTimeout(() => t.continuar(), 450);
    return { destroy() { clearTimeout(reloj); t.revertir(); } };
  }
  /** Prepara el texto oculto y lo suelta cuando aparece. */
  function subir(el: HTMLElement, por: 'letras' | 'palabras' | 'renglones' = 'renglones') {
    const t = revelarTexto(el, { por, esperar: true });
    const vista = alEntrar(el, () => t.continuar());
    return { destroy() { vista.destroy(); t.revertir(); } };
  }
  function leer(el: HTMLElement) {
    const d = dividirTexto(el, { mascara: false });
    const v = vincularScroll(linea({ libre: true, dur: .4, curva: 'lineal' }).desde(d.palabras, { opacidad: .14 }, { escalonar: .1 }),
      { disparador: el, inicio: [0, .85], fin: [1, .45] });
    return { destroy() { v.destroy(); d.revertir(); } };
  }
  function trazar(el: SVGPathElement) {
    return vincularScroll(prepararTrazo(el), { disparador: el.closest('section')!, inicio: [0, .7], fin: [1, .8] });
  }
  function abrirMarco(el: HTMLElement) {
    return alEntrar(el, () => { desvelar(el); });
  }

  onMount(() => {
    const fichas = [...document.querySelectorAll<HTMLElement>('.rejilla i')];
    const onda = linea({ libre: true, dur: .9, curva: 'sine.inOut', repetir: Infinity, idaYVuelta: true })
      .a(fichas, { escala: .35, opacidad: .35 }, { escalonar: { total: 1, desde: 'centro', rejilla: [6, 12] } });
    const vista = new IntersectionObserver(([e]) => { if (e.isIntersecting) onda.continuar(); else onda.pausar(); });
    vista.observe(document.querySelector('.rejilla')!);
    return () => { vista.disconnect(); onda.matar(); };
  });
</script>

<svelte:window onkeydown={e => { if (e.key === 'Escape' && abierto) cerrar(); }} />

<div class="puntero" use:seguirPuntero></div>

<main inert={!!abierto} use:fondoPorSeccion>
  <header>
    <span class="mono" role="presentation" onpointerenter={e => { if (!e.currentTarget.children.length) mezclarTexto(e.currentTarget); }}>Jared / portafolio</span>
    <a href="#contacto" data-cursor="ir" use:magnetico>Contacto</a>
  </header>

  <section class="inicio" data-fondo="#ece9e2">
    <h1 use:subir={'letras'}>Hago software que se mueve bien</h1>
    <p use:subir={'renglones'}>Una página de prueba para el motor de movimiento. Cada sección usa uno de los efectos que aparecen en los portafolios de referencia.</p>
  </section>

  <div class="banda" use:marquesina><div class="grupo"><span>Rust</span><span>Svelte</span><span>Tauri</span><span>Interfaces</span><span>Agentes</span></div></div>

  <section class="manifiesto" data-fondo="#1c2b3a" data-tinta="#ece9e2"><p use:leer>El movimiento explica de dónde viene cada cosa y a dónde va. Si se siente natural, nadie lo nota. Si se traba un instante, es lo único que se ve.</p></section>

  <section class="marcos" data-fondo="#e6c7ae">
    <div class="marco" use:abrirMarco><div class="interior"><div class="lamina cobre alta" use:paralaje></div></div></div>
    <h2 use:subir>La imagen se abre y se mueve a otro ritmo</h2>
  </section>

  <section class="ancha" data-fondo="#ece9e2" use:seccionHorizontal>
    <div class="ventana"><div class="pista">
      <h2>Proyectos</h2>
      {#each proyectos as proyecto (proyecto.nombre)}
        <button class="proyecto" data-cursor="ver" use:inclinar onclick={e => abrir(e, proyecto)}>
          <span class="lamina {proyecto.tono}"></span><strong>{proyecto.nombre}</strong><small class="mono">{proyecto.tipo}</small>
        </button>
      {/each}
    </div></div>
  </section>

  <section class="proceso" data-fondo="#dfe3cf">
    <svg viewBox="0 0 200 1000" preserveAspectRatio="none" aria-hidden="true"><path use:trazar d="M100 0 C 230 120, 230 260, 100 330 S -30 560, 100 660 S 230 880, 100 1000" /></svg>
    <div class="pila" use:tarjetasApiladas={{ arriba: 110 }}>
      {#each capas as capa, i (capa)}<article class="capa c{i}"><h3>{capa}</h3><span class="mono">{i + 1} de {capas.length}</span></article>{/each}
    </div>
  </section>

  <section class="onda" data-fondo="#cddde6"><h2 use:estirarPorVelocidad>Escalonado desde el centro</h2><div class="rejilla" aria-hidden="true">{#each { length: 72 } as _, i (i)}<i></i>{/each}</div></section>

  <footer id="contacto" data-fondo="#1d2023" data-tinta="#ece9e2">
    <h2 use:subir={'letras'}>Hablemos</h2>
    <button data-cursor="ir" use:magnetico={{ fuerza: .45 }} onclick={e => pasos(e.currentTarget.firstElementChild as HTMLElement,
      [{ escala: .9, en: .2 }, { escala: 1.08, en: .55 }, { escala: 1 }], { libre: true, dur: .6 })}><span>Escribir</span></button>
  </footer>
</main>

{#if abierto}
  <div class="detalle" role="dialog" aria-modal="true" aria-label={abierto.nombre}>
    <div class="lamina {abierto.tono} portada" use:llegada></div>
    <h2 use:titulo>{abierto.nombre}</h2>
    <!-- svelte-ignore a11y_autofocus -->
    <button autofocus onclick={cerrar}>Volver</button>
  </div>
{/if}

<style>
  :global(body) { margin:0; background:#ece9e2; color:#1d2023; font-family:'Bricolage Grotesque Variable',sans-serif; }
  :global(*) { box-sizing:border-box; }
  main { overflow-x:clip; }
  .mono { font-family:'JetBrains Mono',monospace; font-size:14px; }
  header { position:fixed; z-index:5; inset:0 0 auto; display:flex; justify-content:space-between; align-items:center; padding:20px 4vw; }
  a, footer button, .detalle button { color:#1d2023; background:#d9d4c8; border:0; border-radius:999px; padding:14px 24px; font:inherit; font-size:16px; text-decoration:none; cursor:pointer; display:inline-block; }
  :is(a, button):focus-visible { outline:3px solid #26547c; outline-offset:4px; }
  .puntero { width:14px; height:14px; border-radius:50%; background:#4f8fc4; opacity:.8; z-index:9; }
  h1, h2, h3 { font-weight:640; letter-spacing:-.035em; line-height:1; margin:0; text-wrap:balance; }
  h1 { font-size:clamp(52px,10.5vw,176px); max-width:10ch; }
  h2 { font-size:clamp(38px,6vw,96px); }
  .inicio { min-height:100vh; padding:18vh 4vw 8vh; display:flex; flex-direction:column; justify-content:space-between; gap:48px; }
  .inicio p { font-size:20px; line-height:1.5; max-width:46ch; margin:0 0 0 auto; }
  .banda { position:relative; z-index:6; background:#1d2023; color:#ece9e2; padding:22px 0; font-size:clamp(28px,4vw,60px); }
  .grupo { display:flex; } .grupo span { padding:0 .7em; }
  .manifiesto { padding:26vh 4vw; } .manifiesto p { font-size:clamp(30px,4.6vw,72px); line-height:1.14; letter-spacing:-.025em; margin:0; max-width:22ch; }
  .marcos { padding:0 4vw 22vh; display:grid; grid-template-columns:minmax(0,7fr) minmax(0,5fr); gap:4vw; align-items:end; }
  .marco { overflow:clip; border-radius:18px; } .interior { height:80vh; overflow:clip; } .alta { height:calc(100% + 160px); margin-top:-80px; }
  .lamina { display:block; border-radius:inherit; background-size:cover; }
  .cobre { background:radial-gradient(circle at 28% 30%,#f1b98b 0 14%,transparent 14.3%),linear-gradient(160deg,#b4532a 0 55%,#7d3218 55.2%); }
  .azul { background:radial-gradient(circle at 70% 34%,#cfe0ea 0 18%,transparent 18.3%),linear-gradient(20deg,#1c3f5e 0 40%,#3f7397 40.2%); }
  .musgo { background:repeating-radial-gradient(circle at 50% 100%,#5c6b3c 0 30px,#7c8b57 30.5px 60px); }
  .arena { background:repeating-linear-gradient(90deg,#d8b45c 0 34px,#c49a3b 34.5px 68px); }
  .pista { display:flex; align-items:center; gap:3vw; width:max-content; height:100%; padding:0 8vw 0 4vw; } .pista h2 { padding-right:6vw; }
  .proyecto { width:min(74vw,520px); padding:0; border:0; background:none; color:inherit; font:inherit; text-align:left; display:grid; grid-template-columns:1fr auto; gap:14px; align-items:baseline; cursor:pointer; }
  .proyecto .lamina { grid-column:1/-1; aspect-ratio:4/3; border-radius:18px; } .proyecto strong { font-size:26px; font-weight:600; }
  .proceso { position:relative; padding:24vh 4vw; } svg { position:absolute; inset:0; width:100%; height:100%; } path { fill:none; stroke:#b4532a; stroke-width:2; }
  .pila { position:relative; max-width:860px; margin:auto; } .capa { height:58vh; margin-bottom:12vh; border-radius:22px; padding:34px; display:flex; justify-content:space-between; align-items:start; color:#1d2023; } h3 { font-size:clamp(40px,7vw,104px); }
  .c0 { background:#d8b45c; } .c1 { background:#9fb7c6; } .c2 { background:#c9764c; } .c3 { background:#a3ae80; }
  .onda { padding:10vh 4vw 20vh; display:grid; gap:60px; } .rejilla { display:grid; grid-template-columns:repeat(12,1fr); gap:1.4vw; } .rejilla i { aspect-ratio:1; border-radius:50%; background:#26547c; }
  footer { min-height:80vh; padding:12vh 4vw; display:flex; flex-wrap:wrap; gap:40px; align-items:end; justify-content:space-between; } footer h2 { font-size:clamp(64px,15vw,250px); } footer button { color:#1d2023; padding:26px 44px; font-size:20px; } footer button span { display:block; }
  .detalle { position:fixed; inset:0; z-index:8; background:#ece9e2; padding:4vw; display:grid; grid-template-rows:minmax(0,1fr) auto; grid-template-columns:1fr auto; gap:28px; align-items:end; } .portada { grid-column:1/-1; height:100%; border-radius:0; }
  @media (max-width:760px) { .marcos { grid-template-columns:1fr; } .interior { height:56vh; } }
</style>
