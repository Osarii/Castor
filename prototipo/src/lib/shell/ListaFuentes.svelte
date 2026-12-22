<script lang="ts">
  import { authFde, cerrarSesionEscritorio } from '$lib/estado/authEscritorio.svelte';
  import { enEscritorio, guardarLocal, leerLocal } from './escritorio.svelte';
  import { inicialesCuenta } from './navegacionModelo';
  import { menuEntidad, mostrarMenuEntidad } from './menuEntidad';
  import { comandosEscritorio } from './armazonModelo';
  const usuario = $derived(authFde.usuario);
  const nombre = $derived(usuario?.nombreGithub || usuario?.github || usuario?.nombre);
  const accionesAjustes = [
    { id: 'ajustes', text: 'Abrir Ajustes', action: () => seleccionar('ajustes') },
    { id: 'cuentas', text: 'Abrir Cuentas de IA', action: () => seleccionar('llaves') },
    { id: 'consumo', text: 'Ver consumo', action: () => seleccionar('consumo') },
    { id: 'cuotas', text: 'Ver cuotas por cuenta', action: () => seleccionar('cuotas') },
    { id: 'telefono', text: 'Abrir Teléfono', action: () => seleccionar('trabajos') },
  ];
  const accionesPerfil = [
    ...accionesAjustes,
    { id: 'salir', text: 'Cerrar sesión', action: () => { void cerrarSesionEscritorio(); } },
  ];
  import { tick, untrack } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';
  import type { NombreIcono } from '$lib/iconos';
  import { cambio, desplazarHacia, scrollSuave, segmentado } from '$lib/ui/movimiento';
  import PuntoAgente from '$lib/ui/PuntoAgente.svelte';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import type { TonoLado } from '$lib/modulos/hoy/portadaHoyModelo';

  type Fila = { id: string; nombre: string; icono?: NombreIcono; detalle?: string; subdetalle?: string; urlGithub?: string | null; cantidad?: number; ruta?: string; error?: string; trabajando?: boolean; lados?: readonly TonoLado[] };
  type Grupo = { titulo?: string; destino?: string; plegable?: boolean; filas: Fila[]; vacio?: string };
  let { grupos, herramientas, activa, seleccionar, prepararAgentes, nuevaApp }: {
    grupos: Grupo[]; herramientas: Grupo[]; activa: string; seleccionar: (id: string) => void; prepararAgentes?: () => void; nuevaApp?: () => void;
  } = $props();
  let plegados = $state<Record<string, boolean>>({});
  for (const grupo of ['Capacidades', 'Conocimiento', 'Reuniones']) {
    plegados[grupo] = (leerLocal(`quimera:fuentes:${grupo}`) ?? String(grupo !== 'Capacidades')) === 'true';
  }

  $effect(() => {
    const grupo = herramientas.find(g => g.plegable && g.filas.some(f => f.id === activa))?.titulo;
    if (grupo) untrack(() => { plegados[grupo] = false; });
  });

  const marca = Array<TonoLado>(6).fill('lista');
  let abiertas = $state(leerLocal('quimera:fuentes:mas') === 'true');
  let botonMas = $state<HTMLButtonElement>();
  // Llegar a una herramienta por la paleta, un atajo o un enlace también la deja a la vista.
  const herramientaActiva = $derived(herramientas.some(g => g.destino === activa || g.filas.some(f => f.id === activa)));
  $effect(() => { if (herramientaActiva) abiertas = true; });
  async function alternarHerramientas() {
    abiertas = !abiertas;
    guardarLocal('quimera:fuentes:mas', String(abiertas));
    if (!abiertas) return;
    await tick();
    // Sin desborde no hay nada que acercar, y el salto terminaría moviendo la ventana.
    const lista = botonMas?.parentElement;
    if (lista && lista.scrollHeight > lista.clientHeight + 1) desplazarHacia(botonMas, { bloque: 'start', margen: 4 });
  }

  function alternar(grupo: string) {
    plegados[grupo] = !plegados[grupo];
    guardarLocal(`quimera:fuentes:${grupo}`, String(plegados[grupo]));
  }

  let lista = $state<HTMLElement>();
  $effect.pre(() => {
    const agentes = herramientas.find(grupo => grupo.destino === 'agentes')?.filas;
    untrack(() => {
      const foco = document.activeElement;
      if (!(foco instanceof HTMLElement) || !lista?.contains(foco)) return;
      const id = foco.dataset.lateralId;
      if (id?.startsWith('agente:') && !agentes?.some(fila => fila.id === id)) {
        lista.querySelector<HTMLButtonElement>('[data-lateral-id="hoy"]')?.focus({ preventScroll: true });
      }
    });
  });

  function mover(evento: KeyboardEvent) {
    if (evento.defaultPrevented || evento.altKey || evento.metaKey || evento.ctrlKey || !lista?.contains(evento.target as Node)) return;
    if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(evento.key)) return;
    const filas = [...lista.querySelectorAll<HTMLButtonElement>('button:not([inert])')];
    if (!filas.length) return;
    const actual = filas.indexOf(evento.target as HTMLButtonElement);
    const siguiente = evento.key === 'Home' ? 0 : evento.key === 'End' ? filas.length - 1
      : (actual + (evento.key === 'ArrowDown' ? 1 : -1) + filas.length) % filas.length;
    evento.preventDefault();
    filas[siguiente]?.focus();
  }

  function contexto(evento: MouseEvent, fila: Fila) {
    if (['hoy', 'bot-quimera', 'coordinar'].includes(fila.id)) {
      const comando = comandosEscritorio.find(c => c.id === fila.id);
      if (comando) void menuEntidad(evento, { tipo: 'herramienta', acciones: [
        { id: comando.id, text: comando.nombre, action: () => seleccionar(comando.id) },
      ] });
      return;
    }
    if (fila.id === 'apps') {
      const acciones = [{ id: 'abrir', text: 'Abrir', action: () => seleccionar('apps') }];
      if (nuevaApp) acciones.push({ id: 'nueva-app', text: 'Nueva app', action: nuevaApp });
      void menuEntidad(evento, { tipo: 'herramienta', acciones });
      return;
    }
    if (['terminal', 'navegador', 'notas'].includes(fila.id)) {
      void menuEntidad(evento, { tipo: 'herramienta', abrir: () => seleccionar(fila.id) });
      return;
    }
    const tipo = fila.id.startsWith('proyecto:') ? 'proyecto' : fila.id.startsWith('agente:') ? 'agente' : fila.id === 'skills' ? 'skill' : undefined;
    if (tipo) void menuEntidad(evento, { tipo, ruta: fila.ruta, urlGithub: fila.urlGithub, error: fila.error, abrir: () => seleccionar(fila.id) });
  }
</script>

<svelte:window onkeydown={mover} />

{#snippet gruposDe(lista: Grupo[])}
  {#each lista as grupo (grupo.titulo ?? '')}
    {#if grupo.titulo}
      {#if grupo.plegable}
        <button class="grupo" aria-expanded={!plegados[grupo.titulo]} onclick={() => alternar(grupo.titulo!)}>{grupo.titulo}<IndicadorDespliegue abierto={!plegados[grupo.titulo]} /></button>
      {:else if grupo.destino}
        <button class="grupo destino" data-fila aria-current={activa === grupo.destino ? 'page' : undefined}
          onpointerenter={grupo.destino === 'agentes' ? prepararAgentes : undefined}
          onfocus={grupo.destino === 'agentes' ? prepararAgentes : undefined}
          onclick={() => seleccionar(grupo.destino!)}>{grupo.titulo}</button>
      {:else}
        <h2 class="grupo">{grupo.titulo}</h2>
      {/if}
    {/if}
    {#if !grupo.titulo || !plegados[grupo.titulo]}
      {#each grupo.filas as fila (fila.id)}
        <button class="fila" class:con-subdetalle={fila.subdetalle && !fila.lados} aria-label={fila.lados && fila.detalle ? `${fila.nombre}, ${fila.detalle}` : undefined} title={fila.error ?? (fila.subdetalle || fila.lados ? [fila.nombre, fila.subdetalle, fila.detalle].filter(Boolean).join(' · ') : undefined)} data-fila data-lateral-id={fila.id} data-recorrido={fila.id === 'lista-proyectos' ? 'arbol' : undefined} aria-current={activa === fila.id ? 'page' : undefined}
          onpointerenter={grupo.destino === 'agentes' ? prepararAgentes : undefined}
          onfocus={grupo.destino === 'agentes' ? prepararAgentes : undefined}
          onclick={() => seleccionar(fila.id)} oncontextmenu={e => contexto(e, fila)}>
          <span class="marca-fila">
            {#if fila.lados}<FiguraProyecto lados={fila.lados} tamano={20} gruesa />
            {:else if fila.trabajando}
              {#await import('$lib/ui/orbe/Orbe.svelte')}
                <PuntoAgente estado="Trabajando" animar={true} />
              {:then modulo}
                <modulo.default estado="pensando" tamano={20} decorativo />
              {:catch}
                <PuntoAgente estado="Trabajando" animar={true} />
              {/await}
            {:else if fila.id === 'hoy'}<FiguraProyecto lados={marca} tamano={18} gruesa />
            {:else if fila.icono}<Icono nombre={fila.icono} tamano={16} />
            {:else}<PuntoAgente estado={fila.detalle} animar={true} />{/if}
          </span>
          <span class="identidad">
            <span class="nombre" title={fila.error ?? fila.nombre}>{fila.nombre}</span>
            {#if fila.subdetalle && !fila.lados}<span class="subdetalle" title={fila.subdetalle}>{fila.subdetalle}</span>{/if}
          </span>
          {#if fila.cantidad}<span data-recorrido="necesitan" class="dato" class:atencion={fila.cantidad > 0} use:cambio={{ valor: fila.cantidad }} aria-label={`${fila.cantidad} esperan tu decisión`}>{fila.cantidad}</span>
          {:else if fila.detalle && !fila.lados?.length}<span class="dato" class:atencion={fila.detalle === 'Requiere atención'} use:cambio={{ valor: fila.detalle }}>{fila.detalle}</span>{/if}
        </button>
      {:else}
        {#if grupo.vacio}<p>{grupo.vacio}</p>{/if}
      {/each}
    {/if}
  {/each}
{/snippet}

<aside class="fuentes" data-recorrido="riel" aria-label="Lista de fuentes">
  <div class="semaforos" data-tauri-drag-region></div>
  <nav aria-label="Fuentes" bind:this={lista} use:scrollSuave use:segmentado={{ valor: activa, lateral: true, actual: true }}>
    {@render gruposDe(grupos)}
    <div class="espacio-herramientas" aria-hidden="true"></div>
    <button type="button" class="fila mas" bind:this={botonMas} aria-expanded={abiertas} onclick={() => void alternarHerramientas()}>
      <span class="marca-fila"><Icono nombre="mosaico" tamano={16} /></span>
      <span class="identidad"><span class="nombre">Más herramientas</span></span>
      <IndicadorDespliegue abierto={abiertas} />
    </button>
    {#if abiertas}<div class="herramientas">{@render gruposDe(herramientas)}</div>{/if}
  </nav>
  {#if nombre && enEscritorio}
    <div class="perfil">
      <button class="persona" aria-haspopup="menu" onclick={() => void mostrarMenuEntidad({ tipo: 'perfil', acciones: accionesPerfil })}
        aria-label={`Abrir menú de ${nombre}`}>
        {#if usuario?.avatarGithub}<img alt="" src={usuario.avatarGithub} />{:else}<span class="avatar">{inicialesCuenta(nombre)}</span>{/if}
        <span class="nombre">{nombre}</span>
      </button>
      <button class="engranaje" aria-current={activa === 'ajustes' ? 'page' : undefined}
        oncontextmenu={evento => void menuEntidad(evento, { tipo: 'perfil', acciones: accionesAjustes })} aria-label="Abrir Ajustes" title="Abrir Ajustes (⌘,)" onclick={() => seleccionar('ajustes')}><Icono nombre="ajustes" tamano={16} /></button>
    </div>
  {/if}
</aside>

<style>
  .fuentes { width:232px; flex:none; display:flex; flex-direction:column; min-height:0; border-inline-end:1px solid var(--linea); background:var(--menu-fondo); }
  :global(:root[data-translucida]:not([data-solido], [data-solido-sistema])) .fuentes { background:var(--lado-translucido); }
  .semaforos { height:52px; flex:none; }
  nav { flex:1; min-height:0; overflow:auto; padding:0 10px 8px; display:flex; flex-direction:column; }
  nav > :global(*) { flex:none; }
  .fila,.grupo { display:flex; width:100%; gap:8px; align-items:center; text-align:start; padding:0 8px; }
  .fila { height:36px; gap:11px; border-radius:9px; color:var(--txt2); font-size:14px; font-weight:500; }
  /* El espaciador crece con el alto libre; el margen real conserva los 14 px mínimos. */
  nav > .espacio-herramientas { flex:1 0 0; }
  .mas { margin-top:14px; }
  .herramientas { padding-bottom:12px; }
  .herramientas .fila { height:30px; font-size:13px; font-weight:400; }
  @media (hover: hover) {
    button:is(.grupo,.fila):hover:not([aria-current]) { background:var(--hover); }
  }
  :is(.fila,.destino)[aria-current] { background:var(--menu-activo); color:var(--hoy-titulo); font-weight:600; }
  nav:global([data-pastilla]) :is(.fila,.destino)[aria-current] { background:transparent; }
  nav :global(.pastilla-movimiento) { background:var(--menu-activo) !important; box-shadow:var(--vidrio-pastilla-sombra, none) !important; }
  :global(:root[data-ventana-inactiva]) :is(.fila,.destino)[aria-current] { color:var(--txt2); }
  .fila:active { background:var(--sel); }
  .fila :global(svg) { flex:none; }
  .marca-fila { display:grid; place-items:center; width:20px; height:20px; flex:none; }
  .grupo { justify-content:space-between; margin:14px 0 3px; height:22px; border-radius:6px; color:var(--txt2); font:600 12px var(--sans); }
  .fila.con-subdetalle, .herramientas .fila.con-subdetalle { height:40px; }
  .herramientas .con-subdetalle[data-lateral-id^="agente:"] { height:36px; }
  .identidad { display:grid; flex:1; min-width:0; }
  .subdetalle { color:var(--txt3); font-size:11px; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .nombre { min-width:0; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .dato { margin-inline-start:auto; max-width:45%; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; flex:none; font-size:11px; color:var(--txt3); font-variant-numeric:tabular-nums; }
  .atencion { color:var(--atn); }
  .perfil { display:flex; align-items:center; gap:4px; flex:none; border-top:1px solid var(--linea); padding:6px 8px; }
  .persona { flex:1; min-width:0; display:flex; align-items:center; gap:8px; padding:4px; text-align:start; }
  .persona .nombre { font-size:12px; }
  .persona :is(img,.avatar) { width:24px; height:24px; border-radius:50%; flex:none; }
  .avatar { display:grid; place-items:center; color:var(--txt2); background:var(--campo); font-size:10px; }
  .engranaje { display:grid; place-items:center; width:28px; height:28px; }
  .perfil button { border-radius:var(--r-control); }
  .engranaje[aria-current] { background:var(--sel); color:var(--pri-t); }
  .perfil button:hover { background:var(--hover); }
  p { margin:0; padding:4px 8px; color:var(--txt3); font-size:11px; }
</style>
