<script lang="ts">
  import { onDestroy } from 'svelte';
  import { servicioIphone, type EstadoIphone } from '$lib/servicios/iphone';
  import { presenciaMovil } from '$lib/servicios/presenciaMovil';
  import { generarMatrizQr } from '$lib/util/qr';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { enTauri } from '$lib/util/tauri';
  import PantallaAjuste from '$lib/modulos/ajustes/PantallaAjuste.svelte';
  import LineaAjuste from '$lib/modulos/ajustes/LineaAjuste.svelte';
  import FiguraCamino from '$lib/modulos/ajustes/dibujo/FiguraCamino.svelte';
  import CodigoQr from '$lib/modulos/ajustes/dibujo/CodigoQr.svelte';
  import { seisLados } from '$lib/modulos/ajustes/dibujo/piezas';
  import { pasoIphone, tiempoRestante, ultimaVez } from './iphoneModelo';
  import VincularQr from './VincularQr.svelte';

  let { visible = true }: { visible?: boolean } = $props();
  const app = enTauri();
  let estado = $state<EstadoIphone | null>(null);
  let carga = $state('');
  let error = $state('');
  let ocupado = $state(false);
  const paso = $derived(estado ? pasoIphone(estado, Boolean(carga)) : null);
  const matriz = $derived(carga ? generarMatrizQr(carga) : null);
  const telefonos = $derived(estado?.telefonos ?? []);
  const falla = $derived(error || estado?.error || '');
  const textos = $derived(!app ? ['Vinculá tu teléfono', 'Mostrá un código y escanealo con la cámara.']
    : !paso ? [falla ? 'No se pudo comprobar la conexión' : 'Comprobando la conexión', '']
    : paso === 'aprobar' ? [`«${estado?.solicitud?.nombre}» quiere vincularse`, 'Aprobalo solo si tu iPhone muestra este mismo número.']
    : paso === 'codigo' ? ['Escaneá el código', 'Abrí Quimera en el iPhone y apuntá la cámara.']
    : paso === 'sin_tailscale' ? ['Falta abrir Tailscale', 'Abrilo en esta Mac para conectar el iPhone. Si usás un nodo de salida, desactivalo.']
    : paso === 'vinculado' ? [telefonos.length === 1 ? 'Tu iPhone está vinculado' : `${telefonos.length} iPhone vinculados`, 'Podés seguir y controlar tus proyectos desde cualquier lugar.']
    : ['Llevá Quimera en tu iPhone', 'Necesita Tailscale con tu misma cuenta.']);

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

  sondearVisible(leer, 1500, () => visible && app);
  // Salir de la pantalla anula el código que quedó a la vista.
  onDestroy(() => { if (carga) void servicioIphone.olvidarCodigo().catch(() => {}); });
</script>

{#snippet dibujo(ancho: number)}
  {#if paso === 'aprobar' && estado?.solicitud}
    <div class="centro" role="status"><strong class="cifras" aria-label={`Número ${estado.solicitud.comprobacion.split('').join(' ')}`}>{estado.solicitud.comprobacion}</strong>
      <p>Va a poder ver tus proyectos, continuarlos, pausarlos, volver a auditar y cancelar fases.</p></div>
  {:else if paso === 'codigo' && matriz && estado}
    <div class="codigo"><CodigoQr {matriz} etiqueta="Código QR para vincular el iPhone" /><div><span>Vence en</span><strong class="tiempo">{tiempoRestante(estado.segundos_codigo ?? 0)}</strong></div></div>
  {:else}
    <FiguraCamino {ancho} lados={seisLados(telefonos.length ? 'lista' : 'pendiente')} numero={telefonos.length || ''}
      filas={telefonos.length ? telefonos.slice(0, 3).map(t => ({ titulo: t.nombre, dice: ultimaVez(t.visto_en), tono: paso === 'sin_tailscale' ? 'quieto' as const : 'luz' as const })) : [{ titulo: 'Sin iPhone', dice: paso === 'sin_tailscale' ? 'Tailscale está cerrado' : 'Todavía no hay vínculo', tono: 'quieto' }]} />
  {/if}
{/snippet}

<PantallaAjuste titulo={textos[0]} detalle={textos[1] || undefined} dibujo={app ? dibujo : undefined} encabezado="Quimera en tu iPhone" ocupado={ocupado || (app && !paso && !falla)}
  estado={!paso ? undefined : paso === 'aprobar' ? 'Espera tu respuesta' : paso === 'codigo' ? 'Código activo' : paso === 'sin_tailscale' ? 'Sin conexión' : telefonos.length ? 'Vinculado' : 'Sin vincular'} mal={paso === 'aprobar' || paso === 'sin_tailscale'}>
  {#snippet acciones()}
    {#if paso === 'aprobar' && estado?.solicitud}
      {@const s = estado.solicitud}
      <button type="button" class="aj-b grande lleno" disabled={ocupado} onclick={() => hacer(() => servicioIphone.responder(s.id, true))}>Aprobar</button>
      <button type="button" class="aj-b grande" disabled={ocupado} onclick={() => hacer(() => servicioIphone.responder(s.id, false))}>Rechazar</button>
    {:else if paso === 'codigo'}<button type="button" class="aj-b grande" disabled={ocupado} onclick={cancelar}>Cancelar</button>
    {:else if paso === 'inicio'}<button type="button" class="aj-b grande lleno" disabled={ocupado} onclick={crear}>Vincular iPhone</button>
    {:else if paso === 'vinculado'}<button type="button" class="aj-b grande" disabled={ocupado} onclick={crear}>Vincular otro</button>{/if}
  {/snippet}
  {#if falla}<p class="aj-aviso mal" role="alert">{falla}</p>{/if}
  {#if app && estado}
    <LineaAjuste titulo="Entrar con GitHub" detalle="Permite que tu iPhone entre con tu misma cuenta, sin aprobarlo acá.">
      {#snippet control(id, ayuda)}
        <input {id} aria-describedby={ayuda} type="checkbox" checked={estado?.acceso_github ?? true} disabled={ocupado}
          onchange={(e) => {
            const activo = (e.currentTarget as HTMLInputElement).checked;
            void hacer(async () => {
              if (!activo) await presenciaMovil.alCambiarAcceso(false);
              try {
                await servicioIphone.accesoGithub(activo);
              } catch (err) {
                if (!activo) throw new Error('Quedó apagado, pero no se pudo guardar. Revisalo al reabrir Quimera.');
                throw err;
              }
              if (activo) await presenciaMovil.alCambiarAcceso(true);
            });
          }} />
      {/snippet}
    </LineaAjuste>
  {/if}
  {#each telefonos as t (t.id)}
    <LineaAjuste titulo={t.nombre} detalle={t.origen === 'github' ? `Entró con GitHub. ${ultimaVez(t.visto_en)}.` : `${ultimaVez(t.visto_en)}.`}>{#snippet control(id, ayuda)}<button {id} aria-describedby={ayuda} type="button" class="aj-b suelto" disabled={ocupado} onclick={() => quitar(t.id, t.nombre)}>Quitar</button>{/snippet}</LineaAjuste>
  {/each}
  <VincularQr {visible} />
</PantallaAjuste>

<style>
  .centro { display:grid; justify-items:center; align-content:center; gap:18px; min-height:236px; text-align:center; }
  p:not(.aj-aviso) { margin:0; max-width:46ch; font-size:15px; color:var(--txt2); }
  .cifras { font:700 96px/1 var(--titulo); letter-spacing:.08em; color:var(--hoy-titulo); font-variant-numeric:tabular-nums; }
  .codigo { display:flex; flex-wrap:wrap; align-items:center; gap:24px 40px; min-height:236px; }
  .codigo span { display:block; font-size:15px; color:var(--txt2); }
  .tiempo { font:700 64px/1 var(--titulo); color:var(--hoy-titulo); font-variant-numeric:tabular-nums; }
</style>
