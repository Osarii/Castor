<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { proyectos, tareasVisibles, irProyecto, irTarea, irSeccion, abrirPestanaTarea } from '$lib/estado';
  import { tema, cambiarTema } from '$lib/estado/tema.svelte';
  import { aplicaciones, escritorio, abrirPanel, mostrarVentana, minimizarVentana, cerrarPanel, cerrarTrabajo } from '$lib/shell/escritorio.svelte';
  import { olvidarVentanas } from '$lib/shell/ventanasModelo';
  import { elegirProveedor, proveedoresValidos, validarRespuesta, estadoAsistente, describir, resumirContexto, type Proveedor, type Respuesta, type Contexto, type Accion } from './modelo';
  import Panda from './Panda.svelte';
  import { caminarAplicar } from './paseo';

  let { cerrar, acompanar, detener }: { cerrar: () => void; acompanar: (destino: HTMLElement | null, vigente: () => boolean) => Promise<boolean>; detener: () => void } = $props();
  let aplicando = $state(false), interrumpida = $state(false), turno = 0;
  const clave = 'quimera-asistente-proveedor-v1';
  let proveedores = $state<Proveedor[]>([]), proveedor = $state<Proveedor | ''>('');
  let comprobando = $state(false), ocupado = $state(false), error = $state(''), mensaje = $state('');
  let respuesta = $state<Respuesta | null>(null), aplicada = $state(false), campo: HTMLTextAreaElement;
  let captura = $state.raw(capturar());
  let borrador = $state<{ proyecto: string; titulo: string; criterio: string } | null>(null);
  let formulario = $state(false), busqueda = $state(''), resumen = $state('');
  let id = '', vigente = true;
  const estado = $derived(estadoAsistente(ocupado, !!respuesta));
  const resultados = $derived(busqueda ? [
    ...proyectos.lista.filter(p => p.nombre.toLocaleLowerCase('es').includes(busqueda.toLocaleLowerCase('es'))).slice(0, 20).map(p => ({ nombre: p.nombre, abrir: () => irProyecto(p.id) })),
    ...tareasVisibles().filter(t => t.titulo.toLocaleLowerCase('es').includes(busqueda.toLocaleLowerCase('es'))).slice(0, 20).map(t => ({ nombre: t.titulo, abrir: () => irTarea(t.proyecto.id, t.id) })),
  ] : []);

  function capturar() {
    const ps = proyectos.lista.slice(0, 100).map(p => ({ id: p.id, nombre: p.nombre.slice(0, 70) }));
    const ts = tareasVisibles().slice(0, 100).map(t => ({ id: t.id, proyecto: t.proyecto.id, nombre: t.titulo.slice(0, 70), estado: t.estado }));
    const vs = [...escritorio.trabajos.map(v => ({ id: v.id, nombre: v.id === 'principal' ? 'Trabajo principal' : `Trabajo: ${v.navegacion.nav.proyecto ? proyectos.lista.find(p => p.id === v.navegacion.nav.proyecto)?.nombre?.slice(0, 50) ?? 'Proyecto' : 'Sin proyecto'}` })),
      ...escritorio.paneles.map(v => ({ id: v.id, nombre: aplicaciones.find(p => p.id === v.id)?.nombre ?? v.id }))];
    const contexto: Contexto = { proyectos: ps.map(p => p.nombre), tareas: ts.map(t => ({ nombre: t.nombre, estado: t.estado })), ventanas: vs.map(v => v.nombre) };
    return { ps, ts, vs, contexto };
  }
  async function comprobar() {
    if (comprobando || ocupado || document.hidden || !document.hasFocus()) return;
    const consulta = crypto.randomUUID(); id = consulta;
    comprobando = true; error = '';
    try {
      const lista = proveedoresValidos(await invoke('asistente_proveedores', { id: consulta }));
      if (!vigente || id !== consulta) return;
      proveedores = lista;
      let guardado: string | null = proveedor;
      try { guardado = localStorage.getItem(clave); } catch {}
      proveedor = elegirProveedor(lista, guardado);
    } catch { if (vigente && id === consulta) error = 'No se pudieron comprobar las herramientas de IA. Vuelve a comprobar.'; }
    finally { if (vigente && id === consulta) { comprobando = false; id = ''; } }
  }
  function recordar() {
    respuesta = null;
    try { localStorage.setItem(clave, proveedor); }
    catch { error = 'La elección se usará en esta sesión; no se pudo guardar en este equipo.'; }
  }
  function cancelar() {
    if (aplicando) { interrumpida = true; error = 'Recorrido cancelado. Las acciones ya aplicadas se conservan; envía otra consulta para continuar.'; }
    turno++; aplicando = false; detener();
    const anterior = id;
    id = ''; ocupado = false; comprobando = false;
    if (anterior) void invoke('asistente_cancelar', { id: anterior }).catch(() => { if (vigente) error = 'No se pudo cancelar la herramienta; se detendrá como máximo en 70 segundos, incluida la comprobación de sesión.'; });
  }
  async function consultar(e: SubmitEvent) {
    e.preventDefault();
    if (ocupado || aplicando || !proveedor || !mensaje.trim() || document.hidden) return;
    error = ''; respuesta = null; aplicada = false; interrumpida = false; borrador = null; busqueda = ''; resumen = '';
    captura = capturar();
    const consulta = crypto.randomUUID(); id = consulta; ocupado = true;
    try {
      const valor = await invoke('asistente_consultar', { id: consulta, proveedor, mensaje, contexto: captura.contexto });
      if (vigente && id === consulta) respuesta = validarRespuesta(valor, captura.contexto);
    } catch (e) { if (vigente && id === consulta) error = String(e); }
    finally { if (vigente && id === consulta) { ocupado = false; id = ''; } }
  }
  function destinoVigente(a: Accion) {
    if (a.tipo === 'proyecto' || a.tipo === 'borrador') return proyectos.lista.some(p => p.id === captura.ps[a.proyecto]?.id);
    if (a.tipo === 'tarea') return tareasVisibles().some(t => t.id === captura.ts[a.tarea]?.id && t.proyecto.id === captura.ts[a.tarea]?.proyecto);
    if (a.tipo === 'mostrar' || a.tipo === 'minimizar' || a.tipo === 'cerrar') return [...escritorio.trabajos, ...escritorio.paneles].some(v => v.id === captura.vs[a.ventana]?.id);
    return true;
  }
  function destino(a: Accion): HTMLElement | null {
    const buscar = (atributo: string, id: string) => document.querySelector<HTMLElement>(`[${atributo}="${CSS.escape(id)}"]:not([inert]):not([hidden])`);
    switch (a.tipo) {
      case 'mostrar': case 'minimizar': case 'cerrar': return buscar('data-ventana-id', captura.vs[a.ventana].id) ?? buscar('data-ventana', captura.vs[a.ventana].id);
      case 'panel': return buscar('data-ventana-id', a.panel) ?? document.querySelector('.anadir-panel');
      case 'proyecto': case 'borrador': return buscar('data-panda-proyecto', captura.ps[a.proyecto].id);
      case 'tarea': return buscar('data-panda-tarea', captura.ts[a.tarea].id);
      case 'tema': return document.querySelector('[data-panda-tema]');
      case 'buscar': return document.querySelector('[data-recorrido="buscar"]');
      case 'vista': case 'organizar': return document.querySelector('.ventana-escritorio.activa');
      default: return null;
    }
  }
  async function aplicar() {
    if (!respuesta || aplicada || aplicando || interrumpida) return;
    const actual = ++turno;
    const disponible = () => vigente && turno === actual && !document.hidden && document.hasFocus() && !document.querySelector('[aria-modal="true"]');
    aplicando = true; error = '';
    try {
      validarRespuesta(respuesta, captura.contexto);
      if (respuesta.acciones.some(a => !destinoVigente(a))) throw new Error('La app cambió desde la consulta. Envía el mensaje de nuevo para actualizar los destinos.');
      aplicada = await caminarAplicar(respuesta.acciones, a => acompanar(destino(a), disponible), disponible, a => {
        if (!destinoVigente(a)) throw new Error('Un destino se cerró durante la propuesta. Envía el mensaje de nuevo.');
        ejecutar(a);
      });
      if (!aplicada && actual === turno) { interrumpida = true; error = 'No se pudo completar el recorrido. Las acciones ya aplicadas se conservan; envía otra consulta o desactiva Pasear en Ajustes.'; }
    } catch (e) { interrumpida = true; error = String(e); }
    finally { if (actual === turno) aplicando = false; }
  }
  function ejecutar(a: Accion) {
    switch (a.tipo) {
      case 'vista': irSeccion(a.vista); break;
      case 'panel': abrirPanel(a.panel); break;
      case 'mostrar': mostrarVentana(captura.vs[a.ventana].id); break;
      case 'minimizar': minimizarVentana(captura.vs[a.ventana].id); break;
      case 'cerrar': {
        const v = captura.vs[a.ventana].id;
        if (v === 'principal') minimizarVentana(v);
        else if (escritorio.trabajos.some(t => t.id === v)) cerrarTrabajo(v);
        else { const panel = aplicaciones.find(p => p.id === v); if (panel) cerrarPanel(panel.id); }
        break;
      }
      case 'organizar': olvidarVentanas(); escritorio.organizar++; break;
      case 'proyecto': irProyecto(captura.ps[a.proyecto].id); break;
      case 'tarea': { const t = captura.ts[a.tarea]; abrirPestanaTarea(t.id); irTarea(t.proyecto, t.id); break; }
      case 'buscar': busqueda = a.texto; break;
      case 'tema': if (tema.actual !== (a.tema === 'claro' ? 'light' : 'dark')) cambiarTema(); break;
      case 'borrador': borrador = { proyecto: captura.ps[a.proyecto].id, titulo: a.titulo, criterio: a.criterio }; break;
      case 'resumir': resumen = resumirContexto(captura.contexto); break;
    }
  }
  onMount(() => {
    campo?.focus();
    void comprobar();
    const ocultar = () => { if (document.hidden) cancelar(); };
    const cambiarFoco = (e: FocusEvent) => { if (e.target instanceof Element && !e.target.closest('.asistente')) cancelar(); };
    window.addEventListener('blur', cancelar);
    window.addEventListener('focusin', cambiarFoco);
    document.addEventListener('visibilitychange', ocultar);
    return () => {
      vigente = false; cancelar();
      window.removeEventListener('blur', cancelar);
      window.removeEventListener('focusin', cambiarFoco);
      document.removeEventListener('visibilitychange', ocultar);
    };
  });
</script>

<div class="asistente" role="dialog" aria-modal="false" tabindex="-1" aria-label="Asistente Quimera" onkeydown={(e) => { if (e.key === 'Escape' && !formulario) { e.preventDefault(); e.stopPropagation(); cerrar(); } }}>
  <header><Panda {estado} /><div><h2>Tu asistente Quimera</h2><p role="status">{ocupado ? 'Pensando…' : respuesta ? 'Propuesta lista para revisar' : '¿Qué quieres hacer?'}</p></div><button type="button" aria-label="Cerrar asistente" onclick={cerrar}>Cerrar</button></header>
  <div class="contenido">
    <label>Herramienta de IA
      <select bind:value={proveedor} onchange={recordar} disabled={ocupado || aplicando || comprobando || !proveedores.length}>
        {#if !proveedores.length}<option value="">{comprobando ? 'Comprobando sesiones…' : 'Sin sesión compatible'}</option>{/if}
        {#each proveedores as p}<option value={p}>{p === 'codex' ? 'Codex · ChatGPT' : 'Claude Code'}</option>{/each}
      </select>
    </label>
    <p class="ayuda">Usa tu suscripción y puede consumir su cuota. Se envían tu mensaje y los nombres y estados visibles de hasta 100 proyectos y tareas. No se envían archivos ni rutas.</p>
    <p class="ayuda">Codex no está habilitado aquí: todavía no hay una barrera verificada para desactivar todas sus herramientas. Puedes usar Claude Code compatible con una sesión de suscripción.</p>
    {#if !comprobando && !proveedores.length}<p>No hay una sesión compatible comprobada. Inicia sesión en Claude Code y pulsa Volver a comprobar. El asistente de escritorio no está disponible en Android.</p>{/if}
    <button type="button" onclick={comprobar} disabled={comprobando || ocupado || aplicando}>Volver a comprobar</button>
    {#if respuesta}
      <p class="respuesta">{respuesta.texto}</p>
      {#if respuesta.acciones.length}<ol>{#each respuesta.acciones as a}<li>{describir(a, captura.contexto)}</li>{/each}</ol>
        <button class="primario" type="button" onclick={aplicar} disabled={aplicada || aplicando || interrumpida}>{aplicando ? 'El panda acompaña la propuesta…' : aplicada ? 'Propuesta aplicada' : interrumpida ? 'Propuesta interrumpida' : 'Confirmar y aplicar propuesta'}</button>
        {#if aplicando}<button type="button" onclick={cancelar}>Cancelar recorrido y acciones pendientes</button>{/if}
      {/if}
    {/if}
    {#if resumen}<p role="status">{resumen}</p>{/if}
    {#if busqueda}<div><h3>Resultados de «{busqueda}»</h3>{#each resultados as r}<button class="resultado" type="button" onclick={r.abrir}>{r.nombre}</button>{:else}<p>No hay coincidencias en los proyectos y tareas cargados.</p>{/each}</div>{/if}
    {#if borrador}
      <div class="borrador"><h3>Borrador de tarea</h3><label>Título<input bind:value={borrador.titulo} maxlength="200" /></label><label>Criterio<textarea bind:value={borrador.criterio} maxlength="3000" rows="3"></textarea></label><button type="button" onclick={() => formulario = true} disabled={!borrador.titulo.trim()}>Revisar en Nueva tarea</button><p class="ayuda">Todavía no se ha creado ninguna tarea ni se ha iniciado ningún agente.</p></div>
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
    <form onsubmit={consultar}>
      <label>Mensaje<textarea bind:this={campo} bind:value={mensaje} rows="3" maxlength="1000" placeholder="Abre mis proyectos y usa el tema claro" disabled={ocupado || aplicando}></textarea></label>
      {#if ocupado}<button type="button" onclick={cancelar}>Cancelar consulta</button>{:else}<button class="primario" type="submit" disabled={aplicando || comprobando || !proveedor || !mensaje.trim()}>Enviar mensaje</button>{/if}
    </form>
  </div>
</div>
{#if formulario && borrador}
  {#await import('$lib/layout/NuevaTarea.svelte') then modulo}<modulo.default abierto={true} proyectoInicial={borrador.proyecto} tituloInicial={borrador.titulo} criterioInicial={borrador.criterio} alCerrar={() => { formulario = false; campo?.focus(); }} />{/await}
{/if}

<style>
  .asistente{position:relative;width:100%;max-height:calc(100dvh - var(--borde-barra-inferior,72px) - var(--borde-barra-superior,72px) - 16px);display:flex;flex-direction:column;background:var(--panel);color:var(--txt);border:1px solid var(--linea2);border-radius:var(--r-panel);box-shadow:var(--sombra-panel);font-size:var(--f-cuerpo,.875rem)}
  header :global(svg){width:3.5rem;height:3.5rem}header{display:flex;gap:.5rem;align-items:center;padding:1rem;border-bottom:1px solid var(--linea)}header div{flex:1;min-width:0}h2{font-size:1rem;margin:0}h3{font-size:.9375rem;margin:1rem 0 .5rem}header p{margin:.25rem 0 0;color:var(--txt2);font-size:var(--f-sec)}
  .contenido{overflow:auto;padding:1rem;display:grid;gap:.75rem}label,.borrador,form{display:grid;gap:.5rem}input,select,textarea{width:100%;font:inherit;color:var(--txt);background:var(--campo);border:1px solid var(--linea2);border-radius:var(--r-control);padding:.6rem}textarea{resize:vertical;min-height:4rem}textarea::placeholder{color:var(--txt2)}p{margin:0;line-height:1.5;overflow-wrap:anywhere}.ayuda{font-size:var(--f-sec);color:var(--txt2)}.respuesta{white-space:pre-wrap}ol{padding-left:1.3rem;margin:0;line-height:1.6;overflow-wrap:anywhere}
  button{min-height:2.25rem;padding:.4rem .75rem;border:1px solid var(--linea2);border-radius:var(--r-control);color:var(--txt);background:var(--campo)}button:hover:not(:disabled){background:var(--hover)}button:disabled{opacity:.55;cursor:default}.primario{background:var(--pri);color:var(--sobre-pri)}.primario:hover:not(:disabled){background:var(--pri-hover,var(--pri))}.resultado{display:block;width:100%;text-align:left;margin-top:.5rem}button:focus-visible,input:focus-visible,select:focus-visible,textarea:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}[role='alert']{color:var(--rojo)}

</style>
