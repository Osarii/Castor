<script lang="ts">
  import { nav, ir, irProyecto, irTarea, cerrarMenuMovil, proyectos, tareasUI, tareasVisibles, fijarTarea, marcarVista, recordarPestana, tema, cambiarTema } from '$lib/estado';
  import { authFde, cerrarSesionEscritorio } from '$lib/estado/authEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import ModalCrearProyecto from './ModalCrearProyecto.svelte';
  import NuevaTarea from './NuevaTarea.svelte';

  let modalProyecto = $state(false);
  let modalTarea = $state(false);
  let proyectoParaTarea = $state('');
  let abiertos = $state<Record<string, boolean>>({});
  let mas = $state(false);
  let ayuda = $state(false);
  let consulta = $state('');
  let filtro = $state<'todas' | 'necesita' | 'trabajando' | 'dormida'>('todas');
  let campo = $state<HTMLInputElement>();
  const tareas = $derived([...tareasVisibles()].sort((a, b) => Number(b.fijada) - Number(a.fijada)));
  const coincidencias = $derived(tareas.filter((t) => (filtro === 'todas' || t.estado === filtro) && `${t.titulo} ${t.proyecto.nombre} ${t.agente}`.toLocaleLowerCase('es').includes(consulta.toLocaleLowerCase('es'))));
  const saltos = $derived(tareasVisibles().filter((t) => `${t.titulo} ${t.proyecto.nombre} ${t.agente}`.toLocaleLowerCase('es').includes(consulta.toLocaleLowerCase('es'))));

  function abrirNueva(proyectoId = '') { proyectoParaTarea = proyectoId; modalTarea = true; }
  function elegir(proyectoId: string, id: string, pestana?: 'chat' | 'fases' | 'diff' | 'diseno') {
    const destino = pestana ?? tareasUI.pestanas[id] ?? 'chat';
    irTarea(proyectoId, id, destino);
    if (pestana) recordarPestana(id, pestana);
    marcarVista(id);
    tareasUI.buscarAbierto = false;
    consulta = '';
  }
  $effect(() => { if (tareasUI.buscarAbierto) queueMicrotask(() => campo?.focus()); });
  $effect(() => { if (!tareasUI.buscarAbierto) consulta = ''; });
</script>

<svelte:window onkeydown={(e) => {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'j') { e.preventDefault(); tareasUI.buscarAbierto = true; }
  else if (e.key === 'Escape' && tareasUI.buscarAbierto) { e.preventDefault(); tareasUI.buscarAbierto = false; }
}} />

{#if nav.menuMovil}<button type="button" class="sb-fondo" aria-label="Cerrar menú" onclick={cerrarMenuMovil}></button>{/if}
<aside class="sb-wrap isla" class:menu-abierto={nav.menuMovil} aria-label="Navegación principal">
  <div class="marca"><span class="logo"><Logo /></span><b>Castor</b><button aria-label="Buscar tareas" title="Buscar tareas" onclick={() => tareasUI.buscarAbierto = true}><Icono nombre="buscar" /></button></div>
  <nav class="sb-cuerpo" aria-label="Proyectos y tareas">
    <div class="cab-grupo"><span>Proyectos</span><button aria-label="Añadir proyecto" title="Añadir proyecto" onclick={() => modalProyecto = true}><Icono nombre="mas" /></button></div>
    {#if proyectos.cargando}<p class="vacio" role="status">Cargando proyectos…</p>{/if}
    {#if proyectos.error}<p class="vacio" role="alert">No se pudieron cargar los proyectos. {proyectos.error.mensaje}</p>{/if}
    {#each proyectos.lista as p (p.id)}
      {@const delProyecto = coincidencias.filter((t) => t.proyecto.id === p.id)}
      <div class="grupo-proyecto">
        <div class="fila-proyecto">
          <button class="plegar" aria-label={`${abiertos[p.id] === false ? 'Expandir' : 'Plegar'} ${p.nombre}`} aria-expanded={abiertos[p.id] !== false} onclick={() => abiertos[p.id] = abiertos[p.id] === false}><Icono nombre="sig" /></button>
          <button class="nombre-proyecto" class:activo={nav.proyecto === p.id && !nav.tarea} onclick={() => irProyecto(p.id)} title={p.nombre}>{p.nombre}</button>
          <button class="sumar" aria-label={`Nueva tarea en ${p.nombre}`} title="Nueva tarea" onclick={() => abrirNueva(p.id)}><Icono nombre="mas" /></button>
        </div>
        {#if abiertos[p.id] !== false}
          {#each delProyecto as t (t.id)}
            <div class="fila-tarea" class:activa={nav.tarea === t.id}>
              <button class="tarea" class:no-vista={tareasUI.vistas[t.id] !== t.firma} onclick={() => elegir(p.id, t.id)} title={t.titulo}>
                <span class="indicador {t.estado}" aria-label={t.estado === 'necesita' ? 'Te necesita' : t.estado === 'trabajando' ? 'Trabajando' : t.estado === 'hecha' ? 'Hecha' : t.estado === 'error' ? 'Error' : 'Dormida'}>{t.estado === 'necesita' ? '?' : t.estado === 'trabajando' ? '◌' : t.estado === 'hecha' ? '✓' : t.estado === 'error' ? '!' : '·'}</span>
                <span class="texto"><span>{t.titulo}</span>{#if t.agente}<small>{t.agente}</small>{/if}</span>
                {#if tareasUI.vistas[t.id] !== t.firma}<span class="sin-leer" aria-label="Sin leer"><Icono nombre="campana" /></span>{/if}
              </button>
              <button class="pin" aria-label={t.fijada ? `Desfijar ${t.titulo}` : `Fijar ${t.titulo}`} title={t.fijada ? 'Desfijar' : 'Fijar'} class:fijada={t.fijada} onclick={() => fijarTarea(t.id)}><Icono nombre="fijar" /></button>
            </div>
          {/each}
          {#if tareasUI.creando?.proyectoId === p.id}<div class="creando"><span>{tareasUI.creando.titulo}</span><progress aria-label="Preparando tarea"></progress></div>{/if}
          {#if !delProyecto.length && !tareasUI.creando && !consulta && filtro === 'todas'}<p class="vacio-tareas">Sin tareas. Pulsa + para crear una.</p>{/if}
        {/if}
      </div>
    {:else}<div class="vacio">Añade un proyecto para comenzar.</div>{/each}
    {#if tareasUI.error}<p class="vacio" role="alert">No se pudieron actualizar las tareas: {tareasUI.error}</p>{/if}
  </nav>
  <div class="pie">
    <label class="filtro">Filtrar tareas<select bind:value={filtro}><option value="todas">Todas</option><option value="necesita">Te necesitan</option><option value="trabajando">Trabajando</option><option value="dormida">Dormidas</option></select></label>
    <button onclick={() => tareasUI.buscarAbierto = true}><Icono nombre="buscar" />Saltar a tarea <kbd>⌘J</kbd></button>
    <button aria-expanded={mas} onclick={() => mas = !mas}><Icono nombre="menu" />Más</button>
    {#if mas}<div class="mas"><button onclick={() => ir('reuniones')}>Reuniones</button><button onclick={() => ir('escucha')}>Reportes</button><button onclick={() => ir('castor')}>Biblioteca</button></div>{/if}
    <button onclick={() => ayuda = !ayuda} aria-expanded={ayuda}>Atajos y ayuda</button>
    {#if ayuda}<div class="ayuda"><p><kbd>⌘J</kbd> Saltar a tarea o pestaña</p><p><kbd>Esc</kbd> Volver un nivel</p></div>{/if}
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
  .sb-wrap{position:fixed;left:10px;top:10px;bottom:10px;width:252px;z-index:20;border-radius:18px;display:flex;flex-direction:column;padding:14px 10px 10px;background:var(--isla)}.marca{display:flex;align-items:center;gap:9px;padding:0 8px 18px}.logo{width:30px;height:30px;color:var(--ac)}.marca b{font-size:18px;letter-spacing:-.02em;flex:1}.marca button,.cab-grupo button,.sumar,.plegar,.pin{display:grid;place-items:center;width:28px;height:28px;border-radius:7px;color:var(--tx-2)}.marca button:hover,.cab-grupo button:hover,.sumar:hover,.plegar:hover,.pin:hover{background:var(--hover);color:var(--tx)}.marca :global(.ic),.cab-grupo :global(.ic),.sumar :global(.ic){width:16px;height:16px}.sb-cuerpo{min-height:0;overflow:auto;display:flex;flex-direction:column;gap:3px}.cab-grupo{display:flex;align-items:center;justify-content:space-between;padding:0 8px 7px;font-size:12px;font-weight:700;color:var(--tx-2)}.grupo-proyecto{padding:2px 0}.fila-proyecto,.fila-tarea{display:flex;align-items:center;gap:2px}.nombre-proyecto{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;text-align:left;padding:7px 3px;font-size:13px;font-weight:700;color:var(--tx)}.nombre-proyecto.activo{color:var(--ac)}.plegar :global(.ic){width:13px;height:13px;transform:rotate(90deg)}.plegar[aria-expanded='false'] :global(.ic){transform:none}.fila-tarea{margin-left:18px;border-radius:9px}.fila-tarea.activa{background:var(--bloque-2);box-shadow:inset 3px 0 var(--lima)}.tarea{display:flex;align-items:center;gap:7px;min-width:0;flex:1;padding:7px 2px;text-align:left;color:var(--tx-2)}.tarea.no-vista{font-weight:700;color:var(--tx)}.texto{flex:1;min-width:0;display:grid;gap:2px}.texto>span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:12.5px}.texto small{justify-self:start;font-size:10px;font-weight:600;color:var(--ac);background:var(--bloque);padding:1px 5px;border-radius:5px}.indicador{width:18px;height:18px;flex:none;display:grid;place-items:center;border-radius:50%;font-size:12px;font-weight:800;background:var(--bloque);color:var(--tx-3)}.indicador.necesita{background:var(--ambar-bg);color:var(--ambar)}.indicador.trabajando{color:var(--ac);animation:girar 1.2s linear infinite}.indicador.hecha{color:var(--ac)}.indicador.error{color:#bd554b}.sin-leer :global(.ic){width:13px;height:13px;color:var(--ambar)}.pin{width:23px;height:23px;opacity:.2}.fila-tarea:hover .pin,.pin:focus-visible,.pin.fijada{opacity:1}.pin.fijada{color:var(--ac)}.vacio,.vacio-tareas{font-size:12px;line-height:1.4;color:var(--tx-3);padding:8px 10px;margin:0}.vacio-tareas{padding-left:39px}.creando{margin-left:38px;font-size:12px;color:var(--tx-2)}progress{width:100%;height:4px;accent-color:var(--lima)}.pie{margin-top:auto;border-top:1px solid var(--line);padding-top:8px}.pie>button{display:flex;align-items:center;gap:9px;width:100%;min-height:34px;padding:6px 10px;border-radius:8px;text-align:left;font-size:12px;color:var(--tx-2)}.pie>button:hover,.mas button:hover{background:var(--hover);color:var(--tx)}.pie :global(.ic){width:15px;height:15px}.pie kbd{margin-left:auto;font:11px var(--mono)}.filtro{display:grid;gap:4px;padding:5px 10px;color:var(--tx-3);font-size:11px}.filtro select{background:var(--bloque);border:1px solid var(--line);border-radius:7px;color:var(--tx);padding:6px}.mas{display:grid;padding-left:25px}.mas button{padding:5px 8px;text-align:left;border-radius:7px;font-size:12px;color:var(--tx-2)}.ayuda{padding:0 10px;font-size:11px;color:var(--tx-3)}.ayuda p{margin:5px 0}.cuenta-usuario{padding:8px 10px;display:grid;gap:4px;font-size:11px;color:var(--tx-2);overflow-wrap:anywhere}.cuenta-usuario button{text-align:left;color:var(--ac);font-weight:600}.sb-fondo{display:none}.buscador-fondo{position:fixed;inset:0;z-index:50;background:#0b241478;display:grid;place-items:start center;padding:14vh 16px}.buscador-cerrar-fondo{position:absolute;inset:0;width:100%;height:100%;cursor:default}.buscador{position:relative;width:min(560px,100%);max-height:70vh;overflow:auto;background:var(--isla);border-radius:18px;padding:16px;box-shadow:var(--sombra);display:grid;gap:8px}.buscador input{width:100%;padding:12px;background:var(--bloque);border:1px solid var(--line-2);border-radius:9px;color:var(--tx);font:inherit}.salto{padding:9px;border-top:1px solid var(--line)}.salto strong,.salto small{display:block}.salto small{color:var(--tx-3);font-size:11px}.salto div{display:flex;flex-wrap:wrap;gap:4px;margin-top:7px}.salto button{padding:5px 7px;border-radius:6px;background:var(--bloque-2);color:var(--tx-2);font-size:11px}.salto button:hover{background:var(--hover);color:var(--tx)}.buscador p{font-size:13px;color:var(--tx-2)}button:focus-visible,select:focus-visible,input:focus-visible{outline:2px solid var(--ac);outline-offset:2px}@keyframes girar{to{transform:rotate(360deg)}}@media(max-width:720px){.sb-wrap{transform:translateX(calc(-100% - 24px));transition:transform .28s var(--e-out)}.sb-wrap.menu-abierto{transform:none}.sb-fondo{display:block;position:fixed;inset:0;z-index:19;background:#0b24146b}}@media(prefers-reduced-motion:reduce){.sb-wrap{transition:none}.indicador.trabajando{animation:none}}
</style>
