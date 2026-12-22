<script lang="ts">
  import { onDestroy } from 'svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import { servicioIphone, type EstadoIphone } from '$lib/servicios/iphone';
  import { generarMatrizQr } from '$lib/util/qr';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { pasoIphone, tiempoRestante, ultimaVez } from './iphoneModelo';

  let { visible = true }: { visible?: boolean } = $props();
  let estado = $state<EstadoIphone | null>(null);
  let carga = $state('');
  let error = $state('');
  let ocupado = $state(false);
  const paso = $derived(estado ? pasoIphone(estado, Boolean(carga)) : null);
  const matriz = $derived(carga ? generarMatrizQr(carga) : null);

  const texto = (e: unknown) => e instanceof Error ? e.message : String(e);

  async function leer() {
    try {
      estado = await servicioIphone.estado();
      if (!estado.segundos_codigo) carga = '';
    } catch (e) { error = texto(e); }
  }
  async function hacer(accion: () => Promise<unknown>) {
    if (ocupado) return;
    ocupado = true;
    error = '';
    try { await accion(); } catch (e) { error = texto(e); }
    await leer();
    ocupado = false;
  }
  const crear = () => hacer(async () => { carga = await servicioIphone.codigo(); });
  const cancelar = () => hacer(async () => { carga = ''; await servicioIphone.olvidarCodigo(); });
  function quitar(id: string, nombre: string) {
    if (window.confirm(`¿Quitar «${nombre}»? Dejará de ver y controlar los proyectos.`)) void hacer(() => servicioIphone.quitar(id));
  }

  sondearVisible(leer, 1500, () => visible);
  // Salir de la pantalla anula el código que quedó a la vista.
  onDestroy(() => { if (carga) void servicioIphone.olvidarCodigo().catch(() => {}); });
</script>

<Tarjeta titulo="Quimera en tu iPhone">
  <div class="iphone" aria-busy={ocupado}>
    {#if error || estado?.error}<p class="error" role="alert">{error || estado?.error}</p>{/if}
    {#if !paso}
      {#if !error}<EstadoVacio tipo="cargando" titulo="Comprobando la conexión…" />{/if}
    {:else if paso === 'aprobar' && estado?.solicitud}
      {@const s = estado.solicitud}
      <div class="centro" role="status">
        <h3>«{s.nombre}» quiere vincularse</h3>
        <strong class="cifras" aria-label={`Número ${s.comprobacion.split('').join(' ')}`}>{s.comprobacion}</strong>
        <p>Aprobalo solo si tu iPhone muestra este mismo número. Podrá ver tus proyectos, continuarlos, pausarlos, volver a auditar y cancelar fases.</p>
        <div class="acciones">
          <button type="button" class="control-vista primaria-vista" use:relleno disabled={ocupado} onclick={() => hacer(() => servicioIphone.responder(s.id, true))}>Aprobar</button>
          <button type="button" class="control-vista" disabled={ocupado} onclick={() => hacer(() => servicioIphone.responder(s.id, false))}>Rechazar</button>
        </div>
      </div>
    {:else if paso === 'codigo' && matriz && estado}
      <div class="centro">
        <div class="marco">
          <svg viewBox="-3 -3 35 35" role="img" aria-label="Código QR para vincular el iPhone">
            <rect x="-3" y="-3" width="35" height="35" fill="var(--blanco-qr)" />
            {#each matriz as fila, r (r)}{#each fila as oscuro, c (c)}
              {#if oscuro}<rect x={c} y={r} width="1" height="1" fill="var(--tinta-qr)" />{/if}
            {/each}{/each}
          </svg>
        </div>
        <p>Abrí Quimera en el iPhone y escaneá el código. Vence en <span class="tiempo">{tiempoRestante(estado.segundos_codigo ?? 0)}</span>.</p>
        <button type="button" class="control-vista" disabled={ocupado} onclick={cancelar}>Cancelar</button>
      </div>
    {:else}
      {#if paso === 'sin_tailscale'}
        <p>Abrí Tailscale en esta Mac para conectar el iPhone. Si usás un nodo de salida, desactivalo.</p>
      {:else if paso === 'inicio'}
        <p>Seguí y controlá tus proyectos desde cualquier lugar. El iPhone necesita Tailscale con tu misma cuenta.</p>
      {/if}
      {#each estado?.telefonos ?? [] as t (t.id)}
        <div class="telefono">
          <Icono nombre="celular" />
          <div><strong>{t.nombre}</strong><small>{ultimaVez(t.visto_en)}</small></div>
          <button type="button" class="control-vista" disabled={ocupado} onclick={() => quitar(t.id, t.nombre)}>Quitar</button>
        </div>
      {/each}
      {#if paso === 'inicio'}
        <button type="button" class="control-vista primaria-vista" use:relleno disabled={ocupado} onclick={crear}>Vincular iPhone</button>
      {:else if paso === 'vinculado'}
        <button type="button" class="control-vista" disabled={ocupado} onclick={crear}>Vincular otro</button>
      {/if}
    {/if}
  </div>
</Tarjeta>

<style>
  .iphone { display:grid; justify-items:start; gap:12px; }
  p { margin:0; max-width:52ch; color:var(--txt2); }
  .centro { display:grid; justify-items:center; justify-self:stretch; gap:14px; text-align:center; }
  h3 { margin:0; font-size:1.125rem; overflow-wrap:anywhere; }
  .marco { width:232px; aspect-ratio:1; overflow:hidden; border-radius:16px; }
  svg { display:block; width:100%; shape-rendering:crispEdges; }
  .cifras { font-size:2.75rem; line-height:1; letter-spacing:.08em; font-variant-numeric:tabular-nums; }
  .tiempo { font-variant-numeric:tabular-nums; }
  .acciones { display:flex; flex-wrap:wrap; justify-content:center; gap:8px; }
  .telefono { display:flex; justify-self:stretch; align-items:center; gap:12px; }
  .telefono div { display:grid; flex:1; min-width:0; }
  .telefono strong { overflow-wrap:anywhere; }
  small { color:var(--txt3); }
  .error { color:var(--rojo); }
</style>
