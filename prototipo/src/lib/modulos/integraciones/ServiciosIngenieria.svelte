<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { enTauri as esEntornoTauri } from '$lib/util/tauri';
  import BotonNuevo from '$lib/ui/botones/BotonNuevo.svelte';

  type Servicio = 'gitlab' | 'linear' | 'supabase' | 'netlify' | 'sentry' | 'vercel' | 'cloudflare' | 'render' | 'terraform';
  type Estado = { servicio: Servicio; conectado: boolean };
  type Elemento = { tipo?: string; nombre?: string; detalle?: string; url?: string };
  const servicios: { id: Servicio; nombre: string; inicial: string; resumen: string; permiso: string; instrucciones: string }[] = [
    { id: 'gitlab', nombre: 'GitLab', inicial: 'GL', resumen: 'Repositorios y proyectos recientes', permiso: 'Token con read_api', instrucciones: 'User Settings → Access Tokens → read_api' },
    { id: 'linear', nombre: 'Linear', inicial: 'L', resumen: 'Equipos y tareas recientes', permiso: 'Clave personal con permiso Read', instrucciones: 'Settings → Security & Access → Personal API keys → Read' },
    { id: 'supabase', nombre: 'Supabase', inicial: 'S', resumen: 'Proyectos y estado de bases de datos', permiso: 'Token limitado a Projects · Read only', instrucciones: 'Account → Access Tokens → scoped token → Projects: read only' },
    { id: 'netlify', nombre: 'Netlify', inicial: 'N', resumen: 'Sitios y estado de despliegues', permiso: 'Personal access token', instrucciones: 'User Settings → Applications → Personal access tokens' },
    { id: 'sentry', nombre: 'Sentry', inicial: 'Se', resumen: 'Organizaciones de monitorización', permiso: 'Token con org:read y project:read', instrucciones: 'Settings → Auth Tokens → org:read + project:read' },
    { id: 'vercel', nombre: 'Vercel', inicial: 'V', resumen: 'Proyectos y framework detectado', permiso: 'Token de acceso Vercel', instrucciones: 'Account Settings → Tokens → limita a lectura de proyectos' },
    { id: 'cloudflare', nombre: 'Cloudflare', inicial: 'CF', resumen: 'Cuentas disponibles', permiso: 'Token con Account:Read', instrucciones: 'My Profile → API Tokens → Create Token → Account:Read' },
    { id: 'render', nombre: 'Render', inicial: 'R', resumen: 'Servicios y tipos de despliegue', permiso: 'API key con permiso Read en Services', instrucciones: 'Account Settings → API Keys → Read only para Services' },
    { id: 'terraform', nombre: 'Terraform', inicial: 'Tf', resumen: 'Organizaciones de infraestructura', permiso: 'User token o team token de lectura', instrucciones: 'HCP Terraform → User settings → Tokens → crea un token con acceso de lectura' },
  ];

  const enTauri = esEntornoTauri();
  let estado = $state<Estado[]>([]);
  let activo = $state<Servicio>('linear');
  let token = $state('');
  let datos = $state<Elemento[]>([]);
  let cargando = $state(false);
  let error = $state('');
  let aviso = $state('');
  let panelDetalle: HTMLDivElement | null = $state(null);
  let campoToken: HTMLInputElement | null = $state(null);

  const conectado = (id: Servicio) => estado.some(e => e.servicio === id && e.conectado);
  const infoActivo = $derived(servicios.find(s => s.id === activo)!);

  function seleccionar(servicio: Servicio) {
    activo = servicio;
    datos = [];
    error = '';
    aviso = '';
    token = '';
    requestAnimationFrame(() => {
      panelDetalle?.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
      campoToken?.focus({ preventScroll: true });
    });
  }

  onMount(() => { if (enTauri) void actualizarEstado(); });

  async function actualizarEstado() {
    error = '';
    try { estado = await invoke<Estado[]>('devtools_servicios_estado'); }
    catch (e) { error = mensajeSeguro(e, 'No se pudo consultar el estado de las conexiones.'); }
  }

  async function conectar() {
    if (!enTauri) {
      error = 'Para guardar la credencial y conectar el servicio, abre Quimera de escritorio.';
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

<section class="servicios" aria-label="Servicios para desarrollo">
  <header>
    <div><p class="kicker">MÁS HERRAMIENTAS</p><h2>Proyectos, tareas y despliegues</h2>
      <p>Conecta los servicios que usas. Quimera guarda cada credencial en el llavero y consulta datos de lectura.</p>
    </div>
    <BotonNuevo onclick={actualizarEstado} disabled={cargando}>Actualizar</BotonNuevo>
  </header>

  {#if !enTauri}<p class="nota">Estas conexiones están disponibles en Quimera para escritorio.</p>{/if}
  <nav class="lista" aria-label="Servicios de desarrollo">
    {#each servicios as servicio (servicio.id)}
      <article class="servicio" class:seleccionado={activo === servicio.id}>
        <button type="button" class="seleccion" aria-pressed={activo === servicio.id} onclick={() => seleccionar(servicio.id)}>
          <span class="marca" aria-hidden="true">{servicio.inicial}</span>
          <span class="nombre">{servicio.nombre}<small>{servicio.resumen}</small></span>
        </button>
        <span class="estado" class:ok={conectado(servicio.id)}><i></i>{conectado(servicio.id) ? 'Conectado' : 'Sin conectar'}</span>
        <span class="accion"><BotonNuevo variante={conectado(servicio.id) ? 'secundario' : 'primario'} onclick={() => seleccionar(servicio.id)} disabled={cargando}>
          {conectado(servicio.id) ? 'Abrir' : 'Conectar'}
        </BotonNuevo></span>
        {#if activo === servicio.id}
          <div class="detalle" bind:this={panelDetalle}>
            <div class="titulo"><div><h3>{infoActivo.nombre}</h3><p>{infoActivo.resumen}</p></div>
              {#if conectado(activo)}<BotonNuevo variante="peligro" onclick={desconectar} disabled={cargando}>Desconectar</BotonNuevo>{/if}
            </div>
            {#if conectado(activo)}
              <div class="acciones"><BotonNuevo variante="primario" onclick={cargar} disabled={cargando}>Consultar ahora</BotonNuevo><span class="nota">Solo lectura · sin cambios en el servicio</span></div>
              {#if datos.length}<ul>{#each datos as dato, i (`${dato.url ?? dato.nombre ?? dato.detalle ?? i}`)}<li>
                {#if dato.tipo}<span class="tipo">{dato.tipo}</span>{/if}
                <strong>{dato.nombre ?? '(sin nombre)'}</strong>{#if dato.detalle}<small>{dato.detalle}</small>{/if}
              </li>{/each}</ul>
              {:else if !cargando}<p class="nota">Pulsa «Consultar ahora» para cargar información reciente.</p>{/if}
            {:else}
              <p class="nota">{infoActivo.instrucciones}. Crea el token con el alcance indicado; Quimera solo lo guarda después de validar el acceso.</p>
              <label class="token">{infoActivo.permiso}<input bind:this={campoToken} type="password" autocomplete="new-password" spellcheck="false" bind:value={token} placeholder="Pega aquí el token" /></label>
              <BotonNuevo variante="primario" onclick={conectar} cargando={cargando} disabled={!token.trim()}>Validar y conectar</BotonNuevo>
              {#if !enTauri}<p class="nota">Guardar credenciales requiere Quimera de escritorio.</p>{/if}
            {/if}
          </div>
        {/if}
      </article>
    {/each}
  </nav>
  {#if cargando}<p class="nota" role="status">Consultando {infoActivo.nombre}…</p>{/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  {#if aviso}<p class="aviso" role="status">{aviso}</p>{/if}
</section>

<style>
  .servicios{display:grid;gap:12px;max-width:1180px}.servicios header{display:flex;align-items:start;justify-content:space-between;gap:12px}.servicios header>div{display:grid;gap:5px}.servicios h2,.servicios h3,.servicios p{margin:0}.servicios h2{font-size:1.15rem}.servicios header p:not(.kicker){color:var(--txt2);font-size:var(--f-sec);line-height:1.45}.kicker{color:var(--pri-t);font-size:.7rem;font-weight:700;letter-spacing:.12em}.lista{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,270px),1fr));gap:8px}.servicio{display:grid;grid-template-columns:minmax(0,1fr) auto;grid-template-rows:auto auto;align-items:center;gap:3px 10px;min-width:0;min-height:72px;padding:9px 10px;border:1px solid var(--linea);border-radius:10px;background:var(--panel);color:var(--txt);transition:border-color .15s,background .15s}.servicio:hover{background:var(--panel-2)}.servicio.seleccionado{border-color:color-mix(in srgb,var(--pri) 55%,var(--linea));box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--pri) 25%,transparent)}.seleccion{grid-column:1;grid-row:1/3;display:flex;align-items:center;gap:9px;min-width:0;padding:0;border:0;background:transparent;color:inherit;text-align:left;cursor:pointer}.seleccion:focus-visible{outline:2px solid var(--focus-line);outline-offset:3px;border-radius:5px}.marca{display:grid;place-items:center;flex:none;width:36px;height:36px;border-radius:9px;background:var(--panel-2);font-size:.75rem;font-weight:750}.nombre{display:grid;gap:2px;min-width:0;font-size:.84rem;font-weight:650}.nombre small{overflow:hidden;text-overflow:ellipsis;color:var(--txt2);font-size:.7rem;font-weight:400;white-space:nowrap}.estado{grid-column:2;grid-row:1;display:flex;align-items:center;gap:5px;color:var(--txt3);font-size:.67rem;white-space:nowrap}.estado i{width:6px;height:6px;border-radius:50%;background:var(--txt3)}.estado.ok{color:var(--ok)}.estado.ok i{background:var(--ok)}.accion{grid-column:2;grid-row:2;justify-self:end}.accion :global(.boton-nuevo){min-height:30px;padding:4px 10px;font-size:.75rem}.detalle{grid-column:1/-1;grid-row:3;display:grid;gap:10px;min-width:0;padding:13px;border:1px solid var(--linea);border-radius:11px;background:var(--panel);scroll-margin-block:16px}.titulo{display:flex;align-items:center;justify-content:space-between;gap:10px}.titulo>div{display:grid;gap:3px}.titulo h3{font-size:.95rem}.titulo p,.nota{color:var(--txt2);font-size:var(--f-sec);line-height:1.45}.token{display:grid;gap:6px;max-width:560px;font-size:var(--f-sec);color:var(--txt2)}.token input{padding:9px 10px;border:1px solid var(--linea2);border-radius:8px;background:var(--campo);color:var(--txt);font:inherit}.acciones{display:flex;align-items:center;flex-wrap:wrap;gap:9px}.detalle ul{display:grid;gap:4px;margin:0;padding:0;list-style:none}.detalle li{display:flex;align-items:baseline;flex-wrap:wrap;gap:7px;padding:8px 0;border-top:1px solid var(--linea);font-size:.8rem}.detalle li strong{overflow-wrap:anywhere}.detalle li small{flex-basis:100%;color:var(--txt2);font-size:.75rem}.tipo{padding:2px 6px;border-radius:5px;background:var(--panel-2);color:var(--txt2);font-size:.65rem}.error{color:var(--error,#b42318);font-size:var(--f-sec)}.aviso{color:var(--ok);font-size:var(--f-sec)}
  @media(max-width:520px){.servicios header{display:grid}.titulo{align-items:start}}
</style>
