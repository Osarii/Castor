<script lang="ts">
  import { plegable, suave } from '$lib/ui/transicion';
  import { onMount, untrack } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen, type UnlistenFn } from '@tauri-apps/api/event';
  import { proyectos, tareasVisibles, irProyecto, irTarea, irSeccion, abrirPestanaTarea } from '$lib/estado';
  import { tema, cambiarTema } from '$lib/estado/tema.svelte';
  import { datosPanel, escritorio, abrirPanel, mostrarVentana, minimizarVentana, cerrarPanel, cerrarTrabajo } from '$lib/shell/escritorio.svelte';
  import { olvidarVentanas } from '$lib/shell/ventanasModelo';
  import { elegirProveedor, proveedoresValidos, validarRespuesta, describir, resumirContexto, type Proveedor, type Respuesta, type Contexto, type Accion, type Estado } from './modelo';
  import Panda from './Panda.svelte';
  import TextoRespuesta from './TextoRespuesta.svelte';
  import { aplicarAcciones } from './orbe';
  import { herramientasAsistente } from '$lib/modulos/registro';

  let { cerrar, alEstado, mensajeInicial = '' }: { cerrar: () => void; alEstado: (estado: Estado, texto: string, respuesta?: string) => void; mensajeInicial?: string } = $props();
  let aplicando = $state(false), interrumpida = $state(false), turno = 0;
  const clave = 'quimera-asistente-proveedor-v1';
  let proveedores = $state<Proveedor[]>([]), proveedor = $state<Proveedor | ''>('');
  let version = $state('');
  // El borrador se copia una vez; abrir el asistente nunca lo envía.
  let comprobando = $state(false), ocupado = $state(false), error = $state(''), mensaje = $state(untrack(() => mensajeInicial));
  let respuesta = $state<Respuesta | null>(null), aplicada = $state(false), campo = $state<HTMLTextAreaElement>();
  let captura = $state.raw(capturar());
  let borrador = $state<{ proyecto: string; titulo: string; criterio: string } | null>(null);
  let formulario = $state(false), busqueda = $state(''), resumen = $state('');
  let id = '', vigente = true;
  let escucha: Promise<UnlistenFn | null>;
  let validandoSesion = $state(false);
  let accionActual = $state(''), editando = $state(false);
  let pasos = $state<string[]>([]);
  let coordinando = $state(false);
  let estadoCoordinador = $state<Estado>('reposo'), textoCoordinador = $state('Coordinador disponible');
  const estado: Estado = $derived(error ? 'error' : comprobando || (ocupado && validandoSesion) ? 'comprobando' : ocupado ? 'pensando' : aplicando ? 'ejecutando' : editando && mensaje.trim() ? 'leyendo' : respuesta?.acciones.length && !aplicada ? 'esperando' : respuesta ? 'listo' : 'reposo');
  const etiqueta = $derived(error ? error : estado === 'comprobando' ? 'Comprobando sesión…' : ocupado ? 'Pensando…' : aplicando ? accionActual : estado === 'leyendo' ? 'Leyendo tu mensaje' : estado === 'esperando' ? 'Revisa la propuesta' : aplicada ? 'Acciones aplicadas' : respuesta ? 'Respuesta lista' : 'Disponible');
  const estadoPanda = $derived(coordinando ? estadoCoordinador : estado);
  const etiquetaPanda = $derived(coordinando ? textoCoordinador : etiqueta);
  $effect(() => {
    const actual = estadoPanda, texto = etiquetaPanda, contenido = coordinando ? undefined : respuesta?.texto;
    untrack(() => alEstado(actual, texto, contenido));
  });
  const resultados = $derived(busqueda ? [
    ...proyectos.lista.filter(p => p.nombre.toLocaleLowerCase('es').includes(busqueda.toLocaleLowerCase('es'))).slice(0, 20).map(p => ({ nombre: p.nombre, abrir: () => irProyecto(p.id) })),
    ...tareasVisibles().filter(t => t.titulo.toLocaleLowerCase('es').includes(busqueda.toLocaleLowerCase('es'))).slice(0, 20).map(t => ({ nombre: t.titulo, abrir: () => irTarea(t.proyecto.id, t.id) })),
  ] : []);

  function capturar() {
    const ps = proyectos.lista.slice(0, 100).map(p => ({ id: p.id, nombre: p.nombre.slice(0, 70) }));
    const ts = tareasVisibles().slice(0, 100).map(t => ({ id: t.id, proyecto: t.proyecto.id, nombre: t.titulo.slice(0, 70), estado: t.estado }));
    const vs = [...escritorio.trabajos.map(v => ({ id: v.id, nombre: v.id === 'principal' ? 'Trabajo principal' : `Trabajo: ${v.navegacion.nav.proyecto ? proyectos.lista.find(p => p.id === v.navegacion.nav.proyecto)?.nombre?.slice(0, 50) ?? 'Proyecto' : 'Sin proyecto'}` })),
      ...escritorio.paneles.map(v => ({ id: v.id, nombre: datosPanel(v.id).nombre }))].slice(0, 20);
    const contexto: Contexto = { proyectos: ps.map(p => p.nombre), tareas: ts.map(t => ({ nombre: t.nombre, estado: t.estado })), ventanas: vs.map(v => v.nombre) };
    return { ps, ts, vs, contexto };
  }
  async function comprobar() {
    if (comprobando || ocupado || document.hidden || !document.hasFocus()) return;
    const consulta = crypto.randomUUID(); id = consulta;
    comprobando = true; error = '';
    try {
      const estado = await invoke<{ proveedores: unknown; version: string }>('asistente_proveedores', { id: consulta });
      const lista = proveedoresValidos(estado.proveedores);
      if (!vigente || id !== consulta) return;
      proveedores = lista; version = /^[0-9.]{1,40}$/.test(estado.version) ? estado.version : '';
      let guardado: string | null = proveedor;
      try { guardado = localStorage.getItem(clave); } catch {}
      proveedor = elegirProveedor(lista, guardado);
    } catch (e) { if (vigente && id === consulta) { proveedores = []; proveedor = ''; error = String(e); } }
    finally { if (vigente && id === consulta) { comprobando = false; id = ''; } }
  }
  function recordar() {
    respuesta = null;
    try { localStorage.setItem(clave, proveedor); }
    catch { error = 'La elección se usará en esta sesión; no se pudo guardar en este equipo.'; }
  }
  function cancelar() {
    if (aplicando) { interrumpida = true; error = 'Acciones pendientes canceladas. Las ya aplicadas se conservan; envía otra consulta para continuar.'; }
    turno++; aplicando = false;
    const anterior = id;
    id = ''; ocupado = false; comprobando = false;
    if (anterior && vigente) error = 'Consulta cancelada. Puedes enviar otro mensaje.';
    if (anterior) void invoke('asistente_cancelar', { id: anterior }).catch(() => { if (vigente) error = 'No se pudo cancelar la herramienta; se detendrá al vencer sus plazos locales y de consulta.'; });
  }
  async function consultar(e: SubmitEvent) {
    e.preventDefault();
    if (ocupado || aplicando || !proveedor || !mensaje.trim() || document.hidden) return;
    editando = false; error = ''; respuesta = null; aplicada = false; interrumpida = false; borrador = null; busqueda = ''; resumen = '';
    pasos = [];
    captura = capturar();
    const consulta = crypto.randomUUID(); id = consulta; ocupado = true; validandoSesion = true;
    try {
      if (!await escucha) validandoSesion = false;
      if (!vigente || id !== consulta) return;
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
  async function aplicar() {
    if (!respuesta || aplicada || aplicando || interrumpida) return;
    const actual = ++turno;
    const disponible = () => vigente && turno === actual;
    aplicando = true; error = '';
    try {
      validarRespuesta(respuesta, captura.contexto);
      if (respuesta.acciones.some(a => !destinoVigente(a))) throw new Error('La app cambió desde la consulta. Envía el mensaje de nuevo para actualizar los destinos.');
      aplicada = await aplicarAcciones(respuesta.acciones, disponible, a => {
        if (!destinoVigente(a)) throw new Error('Un destino se cerró durante la propuesta. Envía el mensaje de nuevo.');
        ejecutar(a);
        pasos = [...pasos, describir(a, captura.contexto)];
      }, (a, i) => { accionActual = `${i + 1}/${respuesta!.acciones.length} · ${describir(a, captura.contexto)}`; });
      if (!aplicada && actual === turno) { interrumpida = true; error = 'Se detuvieron las acciones pendientes. Las ya aplicadas se conservan; envía otra consulta.'; }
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
        else { const panel = escritorio.paneles.find(p => p.id === v); if (panel) cerrarPanel(panel.id); }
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
    escucha = listen<{ id: string }>('asistente:pensando', e => {
      if (vigente && e.payload.id === id) validandoSesion = false;
    }).catch(() => { validandoSesion = false; return null; });
    campo?.focus();
    void comprobar();
    return () => { vigente = false; cancelar(); void escucha.then(parar => parar?.()); };
  });
</script>

<div class="asistente" transition:suave|global role="dialog" aria-modal="false" tabindex="-1" aria-label="Asistente Quimera" onkeydown={(e) => { if (e.key === 'Escape' && !e.isComposing) { e.stopPropagation(); if (!formulario) { e.preventDefault(); cerrar(); } } }}>
  <header><Panda estado={estadoPanda} /><div><h2>Tu asistente Quimera</h2><p role="status">{etiquetaPanda}</p></div><button type="button" aria-label="Cerrar asistente" onclick={cerrar}>Cerrar</button></header>
  <div class="contenido">
    <button type="button" aria-expanded={coordinando} disabled={ocupado || aplicando || comprobando} onclick={() => coordinando = !coordinando}>{coordinando ? 'Volver al asistente' : 'Coordinador de agentes'}</button>
    {#if coordinando}
      {#await herramientasAsistente[0].cargar() then modulo}<modulo.default alEstado={(e, t) => { estadoCoordinador = e; textoCoordinador = t; }} />{:catch}<p role="alert">No se pudo abrir el coordinador. Cierra y vuelve a abrir el asistente.</p>{/await}
    {:else}
    <label>Herramienta de IA
      <select bind:value={proveedor} onchange={recordar} disabled={ocupado || aplicando || comprobando || !proveedores.length}>
        {#if !proveedores.length}<option value="">{comprobando ? 'Comprobando sesiones…' : 'No disponible'}</option>{/if}
        {#each proveedores as p}<option value={p}>{`Claude Code ${version}`}</option>{/each}
      </select>
    </label>
    <details use:plegable class="alcance"><summary>Alcance y privacidad</summary>
    <p class="ayuda">Usa tu suscripción y puede consumir su cuota. Se envían tu mensaje y los nombres y estados visibles de hasta 100 proyectos y tareas. No se envían archivos ni rutas.</p>
    <p class="ayuda">Cada mensaje es independiente; no se envía el historial. Puedes navegar, gestionar ventanas, buscar nombres, cambiar el tema o preparar un borrador. No puede buscar en Internet, clonar, editar archivos ni iniciar agentes.</p>
    <p class="ayuda">Codex no está habilitado aquí: todavía no hay una barrera verificada para desactivar todas sus herramientas. Puedes usar Claude Code compatible con una sesión de suscripción.</p>
    </details>
    {#if !comprobando && !proveedores.length}<p>No hay un proveedor disponible. Revisa el motivo indicado y pulsa Volver a comprobar. El asistente de escritorio no está disponible en Android.</p>{/if}
    <button type="button" onclick={comprobar} disabled={comprobando || ocupado || aplicando}>Volver a comprobar</button>
    {#if ocupado || aplicando}<div class="actividad" role="status"><span class="indicador"></span>{etiqueta}</div>{/if}
    {#if respuesta}
      <div class="respuesta">{#key respuesta.texto}<TextoRespuesta texto={respuesta.texto} />{/key}</div>
      {#if respuesta.acciones.length}<h3>Propuesta</h3><ol>{#each respuesta.acciones as a}<li>{describir(a, captura.contexto)}</li>{/each}</ol>
        <button class="primario" type="button" onclick={aplicar} disabled={aplicada || aplicando || interrumpida}>{aplicando ? 'Aplicando acciones…' : aplicada ? 'Propuesta aplicada' : interrumpida ? 'Propuesta interrumpida' : 'Confirmar y aplicar propuesta'}</button>
        {#if aplicando}<button type="button" onclick={cancelar}>Detener</button>{/if}
      {/if}
    {/if}
    {#if pasos.length}<h3>Acciones realizadas</h3><ol aria-label="Acciones realizadas">{#each pasos as paso}<li>{paso}</li>{/each}</ol>{/if}
    {#if resumen}<p role="status">{resumen}</p>{/if}
    {#if busqueda}<div><h3>Resultados de «{busqueda}»</h3>{#each resultados as r}<button class="resultado" type="button" onclick={r.abrir}>{r.nombre}</button>{:else}<p>No hay coincidencias en los proyectos y tareas cargados.</p>{/each}</div>{/if}
    {#if borrador}
      <div class="borrador"><h3>Borrador de tarea</h3><label>Título<input bind:value={borrador.titulo} maxlength="200" /></label><label>Criterio<textarea bind:value={borrador.criterio} maxlength="3000" rows="3"></textarea></label><button type="button" onclick={() => formulario = true} disabled={!borrador.titulo.trim()}>Revisar en Nueva tarea</button><p class="ayuda">Todavía no se ha creado ninguna tarea ni se ha iniciado ningún agente.</p></div>
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
    <form onsubmit={consultar}>
      <label>Mensaje<textarea bind:this={campo} bind:value={mensaje} onfocus={() => editando = true} oninput={() => editando = true} onblur={() => editando = false} rows="3" maxlength="1000" placeholder="Abre mis proyectos y usa el tema claro" disabled={ocupado || aplicando}></textarea></label>
      {#if ocupado}<button type="button" onclick={cancelar}>Detener</button>{:else}<button class="primario" type="submit" disabled={aplicando || comprobando || !proveedor || !mensaje.trim()}>Enviar mensaje</button>{/if}
    </form>
    {/if}
  </div>
</div>
{#if formulario && borrador}
  {#await import('$lib/layout/NuevaTarea.svelte') then modulo}<modulo.default abierto={true} proyectoInicial={borrador.proyecto} tituloInicial={borrador.titulo} criterioInicial={borrador.criterio} alCerrar={() => { formulario = false; campo?.focus(); }} />{/await}
{/if}

<style>
  .asistente{position:relative;width:100%;max-height:calc(100dvh - var(--borde-barra-inferior,72px) - var(--borde-barra-superior,72px) - 16px);display:flex;flex-direction:column;background:var(--panel);color:var(--txt);border:1px solid var(--linea2);border-radius:var(--r-dialogo);box-shadow:var(--sombra-ventana);font-size:var(--f-base)}
  .alcance{font-size:var(--f-sec);color:var(--txt2)}.alcance summary{cursor:pointer;padding:.5rem 0}.alcance p + p{margin-top:.5rem}.actividad{display:flex;align-items:center;gap:.6rem;padding:.8rem;border-radius:var(--r-control);background:var(--prif);color:var(--pri-t)}.indicador{width:.4rem;height:.4rem;border-radius:50%;background:currentColor;flex:none}
  header :global(svg){width:3.5rem;height:3.5rem}header{display:flex;gap:.5rem;align-items:center;padding:1rem;border-bottom:1px solid var(--linea)}header div{flex:1;min-width:0}h2{font-size:1rem;margin:0}h3{font-size:.9375rem;margin:1rem 0 .5rem}header p{margin:.25rem 0 0;color:var(--txt2);font-size:var(--f-sec)}
  .contenido{overflow:auto;padding:1rem;display:grid;gap:.75rem}label,.borrador,form{display:grid;gap:.5rem}input,select,textarea{width:100%;font:inherit;color:var(--txt);background:var(--campo);border:1px solid var(--linea2);border-radius:var(--r-control);padding:.6rem}textarea{resize:vertical;min-height:4rem}textarea::placeholder{color:var(--txt2)}p{margin:0;line-height:1.5;overflow-wrap:anywhere}.ayuda{font-size:var(--f-sec);color:var(--txt2)}.respuesta{padding:12px;border:1px solid var(--linea2);border-radius:var(--r-panel);background:var(--panel-2)}ol{padding-left:1.3rem;margin:0;line-height:1.6;overflow-wrap:anywhere}
  button{min-height:2.25rem;padding:.4rem .75rem;border:1px solid var(--linea2);border-radius:var(--r-control);color:var(--txt);background:var(--campo)}button:hover:not(:disabled){background:var(--hover)}button:disabled{opacity:.55;cursor:default}.primario{background:var(--vidrio-pri-fondo);color:var(--vidrio-pri-texto);border-color:var(--vidrio-pri-borde);box-shadow:var(--vidrio-pri-sombra);-webkit-backdrop-filter:blur(12px);backdrop-filter:blur(12px)}.primario:hover:not(:disabled){background:var(--vidrio-pri-hover);border-color:var(--vidrio-pri-borde-hover)}.resultado{display:block;width:100%;text-align:left;margin-top:.5rem}button:focus-visible,input:focus-visible,select:focus-visible,textarea:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}[role='alert']{color:var(--rojo)}

  @media(pointer:coarse){button{min-height:44px}}
</style>
