<script lang="ts">
  import { nav, ir, irProyecto, irTarea, cerrarMenuMovil, proyectos, tareasUI, tareasVisibles, fijarTarea, marcarVista, recordarPestana, tema, cambiarTema } from '$lib/estado';
  import { authFde, cerrarSesionEscritorio } from '$lib/estado/authEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import ModalCrearProyecto from './ModalCrearProyecto.svelte';
  import NuevaTarea from './NuevaTarea.svelte';
  import { siguienteQueNecesita } from '$lib/estado/tareasModelo';

  let modalProyecto = $state(false), modalTarea = $state(false), proyectoParaTarea = $state('');
  let abiertos = $state<Record<string, boolean>>({}), mas = $state(false), ayuda = $state(false);
  let consulta = $state(''), filtro = $state<'todas' | 'necesita' | 'trabajando' | 'dormida'>('todas');
  let campo = $state<HTMLInputElement>();
  const tareas = $derived([...tareasVisibles()].sort((a, b) => Number(b.fijada) - Number(a.fijada)));
  const coincidencias = $derived(tareas.filter((t) => (filtro === 'todas' || t.estado === filtro) && `${t.titulo} ${t.proyecto.nombre} ${t.agente}`.toLocaleLowerCase('es').includes(consulta.toLocaleLowerCase('es'))));
  const saltos = $derived(tareasVisibles().filter((t) => `${t.titulo} ${t.proyecto.nombre} ${t.agente}`.toLocaleLowerCase('es').includes(consulta.toLocaleLowerCase('es'))));
  const necesitan = $derived(tareas.filter((t) => t.estado === 'necesita'));
  function saltarSiguiente() {
    const t = siguienteQueNecesita(tareas, nav.tarea);
    if (t) elegir(t.proyecto.id, t.id);
  }
  function abrirNueva(proyectoId = '') { proyectoParaTarea = proyectoId; modalTarea = true; }
  function elegir(proyectoId: string, id: string, pestana?: 'chat' | 'fases' | 'diff' | 'diseno') {
    const destino = pestana ?? tareasUI.pestanas[id] ?? 'chat';
    irTarea(proyectoId, id, destino); if (pestana) recordarPestana(id, pestana);
    marcarVista(id); tareasUI.buscarAbierto = false; consulta = ''; cerrarMenuMovil();
  }
  $effect(() => { if (tareasUI.buscarAbierto) queueMicrotask(() => campo?.focus()); });
  $effect(() => { if (!tareasUI.buscarAbierto) consulta = ''; });
</script>

<svelte:window onkeydown={(e) => {
  if ((e.metaKey || e.ctrlKey) && e.shiftKey && e.key.toLowerCase() === 'j') { e.preventDefault(); saltarSiguiente(); }
  else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'j') { e.preventDefault(); tareasUI.buscarAbierto = true; }
  else if (e.key === 'Escape' && tareasUI.buscarAbierto) { e.preventDefault(); tareasUI.buscarAbierto = false; }
}} />

{#if nav.menuMovil}<button type="button" class="sb-fondo" aria-label="Cerrar menú" onclick={cerrarMenuMovil}></button>{/if}
<aside class="sb-wrap app-sidebar" class:menu-abierto={nav.menuMovil} aria-label="Navegación principal">
  <div class="marca"><span class="logo"><Logo /></span><b>Castor</b><button aria-label="Buscar tareas" title="Buscar tareas" onclick={() => tareasUI.buscarAbierto = true}><Icono nombre="buscar" /></button></div>
  <nav class="sb-cuerpo" aria-label="Proyectos y tareas">
    {#if necesitan.length}
      <section class="bandeja" aria-label="Tareas que te necesitan">
        <div class="cab-grupo"><span>Te necesitan <b class="cuenta">{necesitan.length}</b></span><button aria-label="Ir a la siguiente que te necesita" title="Siguiente que te necesita (⌘⇧J)" onclick={saltarSiguiente}><Icono nombre="sig" /></button></div>
        {#each necesitan as t (t.id)}
          <button class="bandeja-fila" class:activa={nav.tarea === t.id} onclick={() => elegir(t.proyecto.id, t.id, 'fases')}><span class="indicador necesita" aria-hidden="true">?</span><span class="texto"><span>{t.titulo}</span><small>{t.proyecto.nombre} · Revisar fases</small></span></button>
        {/each}
      </section>
    {/if}
    <div class="cab-grupo"><span>Proyectos</span><button aria-label="Añadir proyecto" title="Añadir proyecto" onclick={() => modalProyecto = true}><Icono nombre="mas" /></button></div>
    {#if proyectos.cargando}<p class="vacio" role="status">Cargando proyectos…</p>{/if}
    {#if proyectos.error}<p class="vacio" role="alert">No se pudieron cargar los proyectos. {proyectos.error.mensaje}</p>{/if}
    {#each proyectos.lista as p (p.id)}
      {@const delProyecto = coincidencias.filter((t) => t.proyecto.id === p.id)}
      <div class="grupo-proyecto"><div class="fila-proyecto">
        <button class="plegar" aria-label={`${abiertos[p.id] === false ? 'Expandir' : 'Plegar'} ${p.nombre}`} aria-expanded={abiertos[p.id] !== false} onclick={() => abiertos[p.id] = abiertos[p.id] === false}><Icono nombre="sig" /></button>
        <button class="nombre-proyecto" class:activo={nav.proyecto === p.id && !nav.tarea} onclick={() => { irProyecto(p.id); cerrarMenuMovil(); }} title={p.nombre}>{p.nombre}</button>
        <button class="sumar" aria-label={`Nueva tarea en ${p.nombre}`} title="Nueva tarea" onclick={() => abrirNueva(p.id)}><Icono nombre="mas" /></button>
      </div>
      {#if abiertos[p.id] !== false}
        {#each delProyecto as t (t.id)}
          <div class="fila-tarea" class:activa={nav.tarea === t.id}><button class="tarea" class:no-vista={tareasUI.vistas[t.id] !== t.firma} onclick={() => elegir(p.id, t.id)} title={t.titulo}>
            <span class="indicador {t.estado}" aria-label={t.estado === 'necesita' ? 'Te necesita' : t.estado === 'trabajando' ? 'Trabajando' : t.estado === 'hecha' ? 'Hecha' : t.estado === 'error' ? 'Error' : 'Dormida'}>{t.estado === 'necesita' ? '?' : t.estado === 'trabajando' ? '◌' : t.estado === 'hecha' ? '✓' : t.estado === 'error' ? '!' : '·'}</span>
            <span class="texto"><span>{t.titulo}</span>{#if t.agente}<small>{t.agente}</small>{/if}</span>
            {#if tareasUI.vistas[t.id] !== t.firma}<span class="sin-leer" aria-label="Sin leer"><Icono nombre="campana" /></span>{/if}
          </button><button class="pin" aria-label={t.fijada ? `Desfijar ${t.titulo}` : `Fijar ${t.titulo}`} title={t.fijada ? 'Desfijar' : 'Fijar'} class:fijada={t.fijada} onclick={() => fijarTarea(t.id)}><Icono nombre="fijar" /></button></div>
        {/each}
        {#if tareasUI.creando?.proyectoId === p.id}<div class="creando"><span>{tareasUI.creando.titulo}</span><progress aria-label="Preparando tarea"></progress></div>{/if}
        {#if !delProyecto.length && !tareasUI.creando && !consulta && filtro === 'todas'}<p class="vacio-tareas">Sin tareas. Usa + para crear una.</p>{/if}
      {/if}</div>
    {:else}<div class="vacio">Aún no hay proyectos. Usa + para crear uno.</div>{/each}
    {#if tareasUI.error}<p class="vacio" role="alert">No se pudieron actualizar las tareas: {tareasUI.error}</p>{/if}
  </nav>
  <div class="pie">
    <label class="filtro">Filtrar tareas<select bind:value={filtro}><option value="todas">Todas las tareas</option><option value="necesita">Te necesitan</option><option value="trabajando">Trabajando</option><option value="dormida">En reposo</option></select></label>
    <button onclick={() => tareasUI.buscarAbierto = true}><Icono nombre="buscar" />Saltar a tarea <kbd>⌘J</kbd></button>
    <button aria-expanded={mas} onclick={() => mas = !mas}><Icono nombre="menu" />Más</button>
    {#if mas}<div class="mas"><button onclick={() => { ir('reuniones'); cerrarMenuMovil(); }}>Reuniones</button><button onclick={() => { ir('escucha'); cerrarMenuMovil(); }}>Reportes</button><button onclick={() => { ir('castor'); cerrarMenuMovil(); }}>Biblioteca</button></div>{/if}
    <button onclick={() => ayuda = !ayuda} aria-expanded={ayuda}>Atajos y ayuda</button>
    {#if ayuda}<div class="ayuda"><p><kbd>⌘J</kbd> Saltar a tarea o pestaña</p><p><kbd>⌘⇧J</kbd> Siguiente tarea que te necesita</p><p><kbd>Esc</kbd> Volver un nivel</p></div>{/if}
    <button onclick={() => cambiarTema(document.querySelector('.sb-wrap') as HTMLElement)}><Icono nombre={tema.actual === 'dark' ? 'sol' : 'luna'} />{tema.actual === 'dark' ? 'Modo claro' : 'Modo oscuro'}</button>
    <div class="cuenta-usuario"><span>{authFde.usuario?.correo ?? 'Cuenta FDE'}</span><button onclick={() => void cerrarSesionEscritorio()}>Cerrar sesión</button></div>
  </div>
</aside>
<ModalCrearProyecto abierto={modalProyecto} alCerrar={() => modalProyecto = false} />
<NuevaTarea abierto={modalTarea} proyectoInicial={proyectoParaTarea} alCerrar={() => modalTarea = false} />
{#if tareasUI.buscarAbierto}<div class="buscador-fondo"><button class="buscador-cerrar-fondo" aria-label="Cerrar búsqueda" onclick={() => tareasUI.buscarAbierto = false}></button><div class="buscador" role="dialog" aria-modal="true" aria-label="Saltar a tarea"><input bind:this={campo} type="search" placeholder="Buscar tarea o proyecto…" aria-label="Buscar tarea o proyecto" bind:value={consulta} />
  {#each saltos as t (t.id)}<div class="salto"><strong>{t.titulo}</strong><small>{t.proyecto.nombre} · {t.estado}</small><div>{#each ['chat','fases','diff','diseno'] as pestana}<button onclick={() => elegir(t.proyecto.id, t.id, pestana as 'chat' | 'fases' | 'diff' | 'diseno')}>{pestana === 'diseno' ? 'Diseño' : pestana === 'chat' ? 'Chat' : pestana === 'fases' ? 'Fases' : 'Diff'}</button>{/each}</div></div>{:else}<p>No hay tareas que coincidan.</p>{/each}
</div></div>{/if}

<style>
  .sb-wrap{grid-column:1;position:relative;inset:auto;width:auto;z-index:2;display:flex;flex-direction:column;padding:20px 14px 14px;border:0;border-radius:0;background:var(--marca-bosque);color:var(--marca-crema)}
  .marca{display:flex;align-items:center;gap:10px;padding:0 8px 24px}.logo{width:32px;height:32px;color:var(--marca-lima)}.marca b{font-size:20px;letter-spacing:-.02em;flex:1}.marca button,.cab-grupo button,.sumar,.plegar,.pin{display:grid;place-items:center;min-width:32px;min-height:32px;border-radius:7px;color:#e0ebdf}.marca button:hover,.cab-grupo button:hover,.sumar:hover,.plegar:hover,.pin:hover{background:#ffffff1a;color:#fff}.sb-cuerpo{min-height:0;overflow:auto;display:flex;flex-direction:column;gap:6px}.cab-grupo{display:flex;align-items:center;justify-content:space-between;padding:0 8px 10px;font-size:13px;font-weight:700;color:#d2dfd3}.grupo-proyecto{padding:3px 0}.fila-proyecto,.fila-tarea{display:flex;align-items:center;gap:3px}.nombre-proyecto{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;text-align:left;padding:7px 4px;font-size:14px;font-weight:650;color:#fff}.nombre-proyecto.activo{color:#c3e69c}.plegar :global(.ic){width:14px;height:14px;transform:rotate(90deg)}.plegar[aria-expanded='false'] :global(.ic){transform:none}.fila-tarea{margin-left:18px;padding-left:5px;border-radius:7px}.fila-tarea.activa{background:#ffffff1a;box-shadow:inset 3px 0 var(--marca-lima)}.tarea{display:flex;align-items:center;gap:8px;min-width:0;flex:1;min-height:40px;padding:5px 2px;text-align:left;color:#d2dfd3}.tarea.no-vista{font-weight:700;color:#fff}.texto{flex:1;min-width:0;display:grid;gap:1px}.texto>span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:13px}.texto small{font-size:11px;color:#b6cfb7}.indicador{width:20px;height:20px;flex:none;display:grid;place-items:center;border-radius:50%;font-size:13px;font-weight:800;background:#ffffff1b;color:#d8e1d7}.indicador.necesita{background:#6a4a1c;color:#ffdb99}.indicador.trabajando{color:#b5dd8c;animation:gira 1s linear infinite}.indicador.hecha{color:#b5dd8c}.indicador.error{background:#63332d;color:#ffc1b8}.sin-leer :global(.ic){width:14px;height:14px;color:#ffdb99}.pin{width:30px;height:30px;opacity:.6}.pin:hover,.pin:focus-visible,.pin.fijada{opacity:1}.pin.fijada{color:#c3e69c}.vacio{font-size:13px;line-height:1.45;color:#d2dfd3;padding:9px 10px;margin:0}.vacio-tareas{padding:5px 8px 8px 42px;margin:0;color:#bfcebf;font-size:12px}.creando{margin-left:42px;font-size:12px;color:#d2dfd3}.creando progress{width:100%;height:4px;accent-color:var(--marca-lima)}.pie{margin-top:auto;border-top:1px solid #ffffff35;padding-top:12px}.pie>button{display:flex;align-items:center;gap:9px;width:100%;min-height:40px;padding:7px 10px;border-radius:8px;text-align:left;font-size:13px;color:#d2dfd3}.pie>button:hover,.mas button:hover{background:#ffffff1a;color:#fff}.pie :global(.ic){width:17px;height:17px}.pie kbd{margin-left:auto;font:12px var(--mono);color:#e0ebdf}.filtro{display:grid;gap:5px;padding:4px 10px 10px;color:#d2dfd3;font-size:12px}.filtro select{min-height:38px;background:#174b39;border:1px solid #77917f;border-radius:7px;color:#fff;padding:6px}.mas{display:grid;padding-left:30px}.mas button{min-height:36px;padding:6px 8px;text-align:left;border-radius:7px;font-size:13px;color:#d2dfd3}.ayuda{padding:0 10px;font-size:12px;color:#d2dfd3}.ayuda p{margin:5px 0}.cuenta-usuario{padding:12px 10px 3px;display:grid;gap:5px;font-size:12px;color:#d2dfd3;overflow-wrap:anywhere}.cuenta-usuario button{text-align:left;color:#c3e69c;font-weight:600;min-height:30px}.sb-fondo{display:none}.buscador-fondo{position:fixed;inset:0;z-index:50;background:#0b241478;display:grid;place-items:start center;padding:14vh 16px}.buscador-cerrar-fondo{position:absolute;inset:0;width:100%;height:100%;cursor:default}.buscador{position:relative;width:min(560px,100%);max-height:70vh;overflow:auto;background:var(--superficie);border:1px solid var(--borde);border-radius:12px;padding:18px;box-shadow:var(--sombra-panel);display:grid;gap:8px}.buscador input{width:100%;padding:12px;background:var(--superficie);border:1px solid var(--borde-fuerte);border-radius:8px;color:var(--texto);font:inherit}.salto{padding:10px;border-top:1px solid var(--borde)}.salto strong,.salto small{display:block}.salto small{color:var(--texto-secundario);font-size:12px}.salto div{display:flex;flex-wrap:wrap;gap:6px;margin-top:7px}.salto button{min-height:32px;padding:5px 9px;border-radius:6px;background:var(--superficie-secundaria);color:var(--texto-secundario);font-size:12px}.salto button:hover{background:var(--superficie-hover);color:var(--texto)}.buscador p{font-size:14px;color:var(--texto-secundario)}
  .bandeja{margin-bottom:10px;padding:2px 0 8px;border-bottom:1px solid #ffffff2e}.bandeja .cab-grupo{padding-bottom:4px;color:#ffdb99}.cuenta{display:inline-grid;place-items:center;min-width:20px;height:20px;margin-left:6px;padding:0 6px;border-radius:10px;background:#6a4a1c;color:#ffdb99;font-size:12px}.bandeja-fila{display:flex;align-items:center;gap:8px;width:100%;min-height:44px;padding:5px 8px;border-radius:7px;text-align:left;color:#fff}.bandeja-fila:hover,.bandeja-fila.activa{background:#ffffff1a}.bandeja-fila small{font-size:11px;color:#e8d3a6}
  @media(max-width:720px){.sb-wrap{position:fixed;inset:0 auto 0 0;width:min(304px,calc(100vw - 44px));transform:translateX(-105%);transition:transform var(--t-medio) var(--e-out);box-shadow:var(--sombra-panel)}.sb-wrap.menu-abierto{transform:none}.sb-fondo{display:block;position:fixed;inset:0;z-index:29;background:#0b241478}}
  @media(prefers-reduced-motion:reduce){.indicador.trabajando{animation:none}.sb-wrap{transition:none}}
</style>
