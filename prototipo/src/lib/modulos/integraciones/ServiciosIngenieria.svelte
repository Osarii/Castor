<script lang="ts">
  import { onMount, tick, type Snippet } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { enTauri as esEntornoTauri } from '$lib/util/tauri';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import type { NombreIcono } from '$lib/iconos';
  import type { FilaComplemento, GrupoComplementos } from './IntegracionesPanel.svelte';

  let { contenido }: { contenido: Snippet<[GrupoComplementos]> } = $props();

  type Servicio = 'gitlab' | 'linear' | 'supabase' | 'netlify' | 'sentry' | 'vercel' | 'cloudflare' | 'render' | 'terraform';
  type Estado = { servicio: Servicio; conectado: boolean };
  type Elemento = { tipo?: string; nombre?: string; detalle?: string; url?: string };
  const servicios: { id: Servicio; nombre: string; icono: NombreIcono; resumen: string; permiso: string; instrucciones: string }[] = [
    { id: 'gitlab', nombre: 'GitLab', icono: 'codigo', resumen: 'Repositorios y proyectos recientes', permiso: 'Token con read_api', instrucciones: 'User Settings → Access Tokens → read_api' },
    { id: 'linear', nombre: 'Linear', icono: 'check', resumen: 'Equipos y tareas recientes', permiso: 'Clave personal con permiso Read', instrucciones: 'Settings → Security & Access → Personal API keys → Read' },
    { id: 'supabase', nombre: 'Supabase', icono: 'modelo', resumen: 'Proyectos y estado de bases de datos', permiso: 'Token limitado a Projects · Read only', instrucciones: 'Account → Access Tokens → scoped token → Projects: read only' },
    { id: 'netlify', nombre: 'Netlify', icono: 'globo', resumen: 'Sitios y estado de despliegues', permiso: 'Personal access token', instrucciones: 'User Settings → Applications → Personal access tokens' },
    { id: 'sentry', nombre: 'Sentry', icono: 'onda', resumen: 'Organizaciones de monitorización', permiso: 'Token con org:read y project:read', instrucciones: 'Settings → Auth Tokens → org:read + project:read' },
    { id: 'vercel', nombre: 'Vercel', icono: 'globo', resumen: 'Proyectos y framework detectado', permiso: 'Token de acceso Vercel', instrucciones: 'Account Settings → Tokens → limita a lectura de proyectos' },
    { id: 'cloudflare', nombre: 'Cloudflare', icono: 'escudo', resumen: 'Cuentas disponibles', permiso: 'Token con Account:Read', instrucciones: 'My Profile → API Tokens → Create Token → Account:Read' },
    { id: 'render', nombre: 'Render', icono: 'monitor', resumen: 'Servicios y tipos de despliegue', permiso: 'API key con permiso Read en Services', instrucciones: 'Account Settings → API Keys → Read only para Services' },
    { id: 'terraform', nombre: 'Terraform', icono: 'nodo', resumen: 'Organizaciones de infraestructura', permiso: 'User token o team token de lectura', instrucciones: 'HCP Terraform → User settings → Tokens → crea un token con acceso de lectura' },
  ];

  const enTauri = esEntornoTauri();
  let estado = $state<Estado[]>([]);
  let activo = $state<Servicio>('linear');
  let token = $state('');
  let datos = $state<Elemento[]>([]);
  let cargando = $state(false);
  let error = $state(''), errorEstado = $state('');
  let consultandoEstado = $state(false);
  let aviso = $state('');
  let campoToken: HTMLInputElement | null = $state(null);

  const conectado = (id: Servicio) => estado.some(e => e.servicio === id && e.conectado);
  const infoActivo = $derived(servicios.find(s => s.id === activo)!);

  const filas = $derived<FilaComplemento[]>(servicios.map(servicio => {
    const lista = conectado(servicio.id);
    const conocida = estado.some(fila => fila.servicio === servicio.id);
    return {
      id: servicio.id, nombre: servicio.nombre, icono: servicio.icono, conectado: lista,
      estado: lista ? 'Conectado' : conocida ? 'Sin conectar' : consultandoEstado ? 'Consultando…' : enTauri ? 'Sin confirmar' : 'Disponible en escritorio',
      accion: lista ? 'Abrir' : 'Conectar',
      bloqueada: cargando && servicio.id !== activo,
      alAbrir: () => seleccionar(servicio.id),
    };
  }));

  function seleccionar(servicio: Servicio) {
    if (activo === servicio) {
      void tick().then(() => campoToken?.focus({ preventScroll: true }));
      return;
    }
    activo = servicio;
    datos = [];
    error = '';
    aviso = '';
    token = '';
    void tick().then(() => {
      campoToken?.focus({ preventScroll: true });
    });
  }

  onMount(() => { if (enTauri) void actualizarEstado(); });

  async function actualizarEstado() {
    consultandoEstado = true; errorEstado = '';
    try { estado = await invoke<Estado[]>('devtools_servicios_estado'); }
    catch (e) { errorEstado = mensajeSeguro(e, 'No se pudo consultar el estado de las conexiones.'); }
    finally { consultandoEstado = false; }
  }

  async function conectar() {
    if (!enTauri) {
      error = 'Para guardar la credencial y conectar el servicio, abrí Quimera de escritorio.';
      return;
    }
    if (!token.trim() || cargando) return;
    cargando = true; error = ''; aviso = '';
    try {
      const respuesta = await invoke<{ elementos?: Elemento[] }>('devtools_servicios_conectar', { servicio: activo, token: token.trim() });
      estado = [...estado.filter(e => e.servicio !== activo), { servicio: activo, conectado: true }];
      datos = respuesta.elementos ?? []; token = '';
      aviso = `${infoActivo.nombre} quedó conectado. Las consultas de esta pantalla son de solo lectura.`;
    } catch (e) { error = mensajeSeguro(e, `No se pudo conectar ${infoActivo.nombre}.`); }
    finally { cargando = false; }
  }

  async function cargar() {
    cargando = true; error = ''; aviso = '';
    try {
      const respuesta = await invoke<{ elementos?: Elemento[] }>('devtools_servicios_listar', { servicio: activo });
      datos = respuesta.elementos ?? [];
      aviso = `Se consultaron ${datos.length} elementos de ${infoActivo.nombre}.`;
    } catch (e) { error = mensajeSeguro(e, `No se pudo leer ${infoActivo.nombre}.`); }
    finally { cargando = false; }
  }

  async function desconectar() {
    if (!confirm(`¿Quitar la credencial de ${infoActivo.nombre} del llavero de este dispositivo?`)) return;
    cargando = true; error = ''; aviso = '';
    try {
      await invoke('devtools_servicios_desconectar', { servicio: activo });
      estado = [...estado.filter(e => e.servicio !== activo), { servicio: activo, conectado: false }];
      datos = []; aviso = `${infoActivo.nombre} quedó desconectado.`;
    } catch (e) { error = mensajeSeguro(e, `No se pudo desconectar ${infoActivo.nombre}.`); }
    finally { cargando = false; }
  }

  function mensajeSeguro(e: unknown, respaldo: string) {
    const texto = e instanceof Error ? e.message : String(e ?? '');
    return texto && texto.length < 240 ? texto : respaldo;
  }
</script>

{#snippet detalle(id: string)}
  {#if id === activo}
    <p>{infoActivo.resumen}</p>
    {#if conectado(activo)}
      <div class="acciones">
        <BotonPagina tamano="fila" onclick={cargar} ocupado={cargando}>Consultar ahora</BotonPagina>
        <BotonPagina tamano="fila" variante="discreto" onclick={desconectar} disabled={cargando}>Desconectar</BotonPagina>
      </div>
      <p>Solo lectura</p>
      {#if datos.length}
        <ul>
          {#each datos as dato, i (i)}
            <li>
              <strong>{dato.nombre ?? '(sin nombre)'}</strong>
              {#if dato.tipo}<span>{dato.tipo}</span>{/if}
              {#if dato.detalle}<p>{dato.detalle}</p>{/if}
            </li>
          {/each}
        </ul>
      {/if}
    {:else}
      <p>{infoActivo.instrucciones}. Creá la credencial con ese permiso. Quimera la guarda en el llavero cuando valida el acceso.</p>
      <label>{infoActivo.permiso}
        <input bind:this={campoToken} type="password" autocomplete="new-password" spellcheck="false" bind:value={token} placeholder="Pegá la credencial" />
      </label>
      <BotonPagina tamano="fila" onclick={conectar} ocupado={cargando} disabled={!token.trim()}>Validar y conectar</BotonPagina>
      {#if !enTauri}<p>Guardá las credenciales desde Quimera de escritorio.</p>{/if}
    {/if}
    {#if cargando}<p role="status">Consultando {infoActivo.nombre}…</p>{/if}
    {#if error}<p role="alert">{error} {conectado(activo) ? 'Probá la acción de nuevo.' : 'Revisá la credencial y volvé a intentar.'}</p>{/if}
    {#if aviso}<p role="status">{aviso}</p>{/if}
  {/if}
{/snippet}

{#snippet avisos()}
  {#if consultandoEstado}<p role="status">Consultando los servicios de ingeniería…</p>{/if}
  {#if errorEstado}<p role="alert">{errorEstado} Probá «Actualizar estado» de nuevo.</p>{/if}
{/snippet}

{@render contenido({ filas, detalle, actualizar: actualizarEstado, actualizando: consultandoEstado, avisos })}

<style>
  p, span { margin:0; color:var(--txt2); overflow-wrap:anywhere; }
  label { display:grid; gap:6px; color:var(--txt2); }
  input { box-sizing:border-box; width:100%; padding:8px 12px; border:0; border-radius:8px; background:var(--hoy-suave); color:var(--txt); font:inherit; }
  input:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
  .acciones { display:flex; flex-wrap:wrap; gap:6px; }
  ul { display:grid; gap:12px; margin:0; padding:0; list-style:none; }
  li { overflow-wrap:anywhere; }
  li span { margin-inline-start:8px; }
  [role='alert'] { color:var(--hoy-rojo-texto); }
</style>
