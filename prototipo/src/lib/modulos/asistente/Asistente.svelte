<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { proyectos, tareasVisibles, irProyecto, irTarea, irSeccion, abrirPestanaTarea } from '$lib/estado';
  import { tema, cambiarTema } from '$lib/estado/tema.svelte';
  import { aplicaciones, escritorio, abrirPanel, mostrarVentana, minimizarVentana, cerrarPanel, cerrarTrabajo } from '$lib/shell/escritorio.svelte';
  import { olvidarVentanas } from '$lib/shell/ventanasModelo';
  import { elegirProveedor, proveedoresValidos, validarRespuesta, estadoAsistente, describir, resumirContexto, type Proveedor, type Respuesta, type Contexto, type Accion } from './modelo';
  import Panda from './Panda.svelte';
  import { Dictado, type Voz } from './voz';

  let { cerrar }: { cerrar: () => void } = $props();
  const clave = 'quimera-asistente-proveedor-v1';
  let proveedores = $state<Proveedor[]>([]), proveedor = $state<Proveedor | ''>('');
  let comprobando = $state(false), ocupado = $state(false), error = $state(''), mensaje = $state('');
  let respuesta = $state<Respuesta | null>(null), aplicada = $state(false), campo: HTMLTextAreaElement;
  let captura = $state.raw(capturar());
  let borrador = $state<{ proyecto: string; titulo: string; criterio: string } | null>(null);
  let formulario = $state(false), busqueda = $state(''), resumen = $state('');
  let id = '', vigente = true;
  let voz = $state<Voz>({ estado: 'reposo', texto: '', error: '' });
  let aceptarApple = $state(false), pedirApple = $state(false), mac = $state(false);
  const dictado = new Dictado(
    (operacion, id, aceptarApple) => invoke('asistente_voz', { operacion, id, aceptarApple }),
    (valor, terminado) => {
      if (!vigente) return;
      voz = valor;
      if (valor.estado === 'consentimiento') pedirApple = true;
      if (terminado && valor.texto) {
        const texto = [mensaje.trimEnd(), valor.texto].filter(Boolean).join(' ');
        mensaje = texto.slice(0, 1000);
        if (texto.length > 1000) voz = { ...valor, error: 'El mensaje llegó al límite de 1000 caracteres. Revisa el texto: se recortó el final del dictado.' };
      }
    },
  );
  const grabando = $derived(voz.estado === 'preparando' || voz.estado === 'escuchando');
  const dictando = $derived(grabando || voz.estado === 'transcribiendo');
  const estado = $derived(estadoAsistente(ocupado, !!respuesta, voz.estado === 'escuchando'));
  function hablar() {
    if (!ocupado && !dictando && !document.hidden && (!pedirApple || aceptarApple)) dictado.iniciar(aceptarApple);
  }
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
    const anterior = id;
    id = ''; ocupado = false; comprobando = false;
    if (anterior) void invoke('asistente_cancelar', { id: anterior }).catch(() => { if (vigente) error = 'No se pudo cancelar la herramienta; se detendrá como máximo en 70 segundos, incluida la comprobación de sesión.'; });
  }
  async function consultar(e: SubmitEvent) {
    e.preventDefault();
    if (ocupado || dictando || !proveedor || !mensaje.trim() || document.hidden) return;
    error = ''; respuesta = null; aplicada = false; borrador = null; busqueda = ''; resumen = '';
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
  function aplicar() {
    if (!respuesta || aplicada) return;
    try {
      validarRespuesta(respuesta, captura.contexto);
      if (respuesta.acciones.some(a => !destinoVigente(a))) throw new Error('La app cambió desde la consulta. Envía el mensaje de nuevo para actualizar los destinos.');
      for (const a of respuesta.acciones) {
        if (!destinoVigente(a)) throw new Error('Un destino se cerró durante la propuesta. Envía el mensaje de nuevo.');
        ejecutar(a);
      }
      aplicada = true;
    } catch (e) { error = String(e); }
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
    mac = /Mac/.test(navigator.platform);
    campo?.focus();
    void comprobar();
    const soltar = () => { void dictado.detener(); };
    const perderFoco = () => { cancelar(); void dictado.detener(true); };
    const cambiarFoco = (e: FocusEvent) => { if (e.target instanceof Element && !e.target.closest('.asistente')) perderFoco(); };
    const ocultar = () => { if (document.hidden) { cancelar(); perderFoco(); } };
    const tecla = (e: KeyboardEvent) => { if (e.code === 'Space') soltar(); };
    window.addEventListener('pointerup', soltar);
    window.addEventListener('pointercancel', perderFoco);
    window.addEventListener('keyup', tecla);
    window.addEventListener('blur', perderFoco);
    window.addEventListener('focusin', cambiarFoco);
    document.addEventListener('visibilitychange', ocultar);
    return () => {
      vigente = false; cancelar(); void dictado.detener(true);
      window.removeEventListener('pointerup', soltar);
      window.removeEventListener('pointercancel', perderFoco);
      window.removeEventListener('keyup', tecla);
      window.removeEventListener('blur', perderFoco);
      window.removeEventListener('focusin', cambiarFoco);
      document.removeEventListener('visibilitychange', ocultar);
    };
  });
</script>

<div class="asistente" role="dialog" aria-modal="false" tabindex="-1" aria-label="Asistente Quimera" onkeydown={(e) => { if (e.key === 'Escape' && !formulario) { e.preventDefault(); e.stopPropagation(); cerrar(); } }}>
  <header><Panda {estado} /><div><h2>Tu asistente Quimera</h2><p role="status">{voz.estado === 'escuchando' ? 'Micrófono activo · Escuchando…' : voz.estado === 'preparando' ? 'Preparando voz: revisa los permisos de macOS' : ocupado ? 'Pensando…' : respuesta ? 'Propuesta lista para revisar' : '¿Qué quieres hacer?'}</p></div><button type="button" aria-label="Cerrar asistente" onclick={cerrar}>Cerrar</button></header>
  <div class="contenido">
    <label>Herramienta de IA
      <select bind:value={proveedor} onchange={recordar} disabled={ocupado || comprobando || !proveedores.length}>
        {#if !proveedores.length}<option value="">{comprobando ? 'Comprobando sesiones…' : 'Sin sesión compatible'}</option>{/if}
        {#each proveedores as p}<option value={p}>{p === 'codex' ? 'Codex · ChatGPT' : 'Claude Code'}</option>{/each}
      </select>
    </label>
    <p class="ayuda">Usa tu suscripción y puede consumir su cuota. Se envían tu mensaje y los nombres y estados visibles de hasta 100 proyectos y tareas. No se envían archivos ni rutas.</p>
    <p class="ayuda">Codex no está habilitado aquí: todavía no hay una barrera verificada para desactivar todas sus herramientas. Puedes usar Claude Code compatible con una sesión de suscripción.</p>
    {#if !comprobando && !proveedores.length}<p>No hay una sesión compatible comprobada. Inicia sesión en Claude Code y pulsa Volver a comprobar. El asistente de escritorio no está disponible en Android.</p>{/if}
    <button type="button" onclick={comprobar} disabled={comprobando || ocupado}>Volver a comprobar</button>
    {#if respuesta}
      <p class="respuesta">{respuesta.texto}</p>
      {#if respuesta.acciones.length}<ol>{#each respuesta.acciones as a}<li>{describir(a, captura.contexto)}</li>{/each}</ol>
        <button class="primario" type="button" onclick={aplicar} disabled={aplicada}>{aplicada ? 'Propuesta aplicada' : 'Confirmar y aplicar propuesta'}</button>
      {/if}
    {/if}
    {#if resumen}<p role="status">{resumen}</p>{/if}
    {#if busqueda}<div><h3>Resultados de «{busqueda}»</h3>{#each resultados as r}<button class="resultado" type="button" onclick={r.abrir}>{r.nombre}</button>{:else}<p>No hay coincidencias en los proyectos y tareas cargados.</p>{/each}</div>{/if}
    {#if borrador}
      <div class="borrador"><h3>Borrador de tarea</h3><label>Título<input bind:value={borrador.titulo} maxlength="200" /></label><label>Criterio<textarea bind:value={borrador.criterio} maxlength="3000" rows="3"></textarea></label><button type="button" onclick={() => formulario = true} disabled={!borrador.titulo.trim()}>Revisar en Nueva tarea</button><p class="ayuda">Todavía no se ha creado ninguna tarea ni se ha iniciado ningún agente.</p></div>
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
    <form onsubmit={consultar}>
      <label>Mensaje<textarea bind:this={campo} bind:value={mensaje} rows="3" maxlength="1000" placeholder="Abre mis proyectos y usa el tema claro" disabled={ocupado || dictando}></textarea></label>
      {#if mac}
        <button type="button" aria-pressed={grabando} disabled={ocupado || voz.estado === 'transcribiendo' || (pedirApple && !aceptarApple)}
          onpointerdown={(e) => { if (e.button === 0) { e.currentTarget.setPointerCapture(e.pointerId); hablar(); } }}
          onlostpointercapture={() => { void dictado.detener(); }}
          onkeydown={(e) => { if (e.code === 'Space') { e.preventDefault(); if (!e.repeat) hablar(); } }}
          onkeyup={(e) => { if (e.code === 'Space') { e.preventDefault(); void dictado.detener(); } }}
          onblur={() => { if (grabando) void dictado.detener(true); }}>Mantén pulsado para hablar</button>
        <p class="ayuda">Mantén el botón o, con el botón enfocado, la barra espaciadora. Máximo 30 segundos. Al soltar, revisa y edita el texto antes de enviarlo.</p>
        {#if pedirApple}<label class="consentimiento"><input type="checkbox" bind:checked={aceptarApple} disabled={grabando} /> Este equipo no ofrece dictado local en español. Acepto que Apple procese el audio para transcribirlo durante esta sesión.</label>{/if}
        {#if voz.estado === 'transcribiendo'}<p role="status">Micrófono detenido · Terminando transcripción…</p>{/if}
        {#if dictando}<button type="button" onclick={() => { void dictado.detener(true); }}>Cancelar dictado</button>{/if}
        {#if voz.error}<p role="alert">{voz.error}</p>{/if}
      {:else}<p class="ayuda">La voz nativa del asistente está disponible en macOS. Puedes escribir tu mensaje aquí.</p>{/if}
      {#if ocupado}<button type="button" onclick={cancelar}>Cancelar consulta</button>{:else}<button class="primario" type="submit" disabled={dictando || comprobando || !proveedor || !mensaje.trim()}>Enviar mensaje</button>{/if}
    </form>
  </div>
</div>
{#if formulario && borrador}
  {#await import('$lib/layout/NuevaTarea.svelte') then modulo}<modulo.default abierto={true} proyectoInicial={borrador.proyecto} tituloInicial={borrador.titulo} criterioInicial={borrador.criterio} alCerrar={() => { formulario = false; campo?.focus(); }} />{/await}
{/if}

<style>
  .consentimiento{display:flex;align-items:flex-start;font-size:var(--f-sec)}.consentimiento input{width:auto;margin-top:.25rem}
  .asistente{position:fixed;right:1rem;bottom:calc(var(--borde-barra-inferior,72px) + 3.5rem);z-index:55;width:min(26rem,calc(100vw - 2rem));max-height:calc(100dvh - var(--borde-barra-inferior,72px) - var(--borde-barra-superior,72px) - 4rem);display:flex;flex-direction:column;background:var(--panel);color:var(--txt);border:1px solid var(--linea2);border-radius:var(--r-panel);box-shadow:var(--sombra-panel);font-size:var(--f-cuerpo,.875rem)}
  header{display:flex;gap:.5rem;align-items:center;padding:1rem;border-bottom:1px solid var(--linea)}header div{flex:1;min-width:0}h2{font-size:1rem;margin:0}h3{font-size:.9375rem;margin:1rem 0 .5rem}header p{margin:.25rem 0 0;color:var(--txt2);font-size:var(--f-sec)}
  .contenido{overflow:auto;padding:1rem;display:grid;gap:.75rem}label,.borrador,form{display:grid;gap:.5rem}input,select,textarea{width:100%;font:inherit;color:var(--txt);background:var(--campo);border:1px solid var(--linea2);border-radius:var(--r-control);padding:.6rem}textarea{resize:vertical;min-height:4rem}textarea::placeholder{color:var(--txt2)}p{margin:0;line-height:1.5;overflow-wrap:anywhere}.ayuda{font-size:var(--f-sec);color:var(--txt2)}.respuesta{white-space:pre-wrap}ol{padding-left:1.3rem;margin:0;line-height:1.6;overflow-wrap:anywhere}
  button{min-height:2.25rem;padding:.4rem .75rem;border:1px solid var(--linea2);border-radius:var(--r-control);color:var(--txt);background:var(--campo)}button:hover:not(:disabled){background:var(--hover)}button:disabled{opacity:.55;cursor:default}.primario{background:var(--pri);color:var(--sobre-pri)}.primario:hover:not(:disabled){background:var(--pri-hover,var(--pri))}.resultado{display:block;width:100%;text-align:left;margin-top:.5rem}button:focus-visible,input:focus-visible,select:focus-visible,textarea:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}[role='alert']{color:var(--rojo)}
  @media(max-width:480px){.asistente{right:.5rem;width:calc(100vw - 1rem)}}
</style>
