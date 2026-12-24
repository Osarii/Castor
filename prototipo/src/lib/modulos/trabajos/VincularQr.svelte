<script lang="ts">
  import { onMount } from 'svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { irSeccion } from '$lib/estado';
  import {
    actualizarCuentaRegresivaQr, authFde, AVISO_CONSULTOR, desvincularDispositivoReal, generarCodigoQrReal, verificarCanjeCodigo,
  } from '$lib/estado/authEscritorio.svelte';
  import { generarMatrizQr } from '$lib/util/qr';
  import LineaAjuste from '$lib/modulos/ajustes/LineaAjuste.svelte';
  import CodigoQr from '$lib/modulos/ajustes/dibujo/CodigoQr.svelte';
  import { tiempoRestante } from './iphoneModelo';

  // Quimera móvil: el teléfono se vincula a la cuenta de consultor y recibe los avisos de los trabajos.
  let { visible = true }: { visible?: boolean } = $props();
  let montado = $state(false);
  let pidiendo = $state(false);
  const matriz = $derived(authFde.codigoActivo ? generarMatrizQr(authFde.codigoActivo.cargaQr) : null);
  const vencido = $derived(Boolean(authFde.codigoActivo) && authFde.segundosRestantes <= 0);
  const listo = $derived(authFde.configurado && !authFde.cargando && authFde.usuario?.esFde === true);

  onMount(() => { montado = true; });
  async function pedir() {
    pidiendo = true;
    try { await generarCodigoQrReal(); } finally { pidiendo = false; }
  }

  sondearVisible(() => { actualizarCuentaRegresivaQr(); }, 1000, () => montado && visible);
  sondearVisible(async () => {
    if (authFde.usuario && authFde.codigoActivo && authFde.segundosRestantes > 0) await verificarCanjeCodigo();
  }, 2000, () => montado && visible, false);
</script>

<LineaAjuste titulo="Quimera móvil" detalle={!authFde.configurado ? 'Faltan la URL y la clave pública de Supabase para vincular por este medio.' : authFde.cargando ? 'Comprobando tu sesión…' : !listo ? AVISO_CONSULTOR
  : authFde.recienVinculado ? 'Listo: tu teléfono quedó vinculado.' : 'Para recibir los avisos de tus trabajos. El código sirve una vez y se lee con la cámara.'}>
  {#snippet control(id, ayuda)}
    {#if listo}<button {id} aria-describedby={ayuda} type="button" class="aj-b" disabled={pidiendo} onclick={pedir}>{matriz || authFde.recienVinculado ? 'Generar otro código' : 'Mostrar código'}</button>
    {:else if !authFde.cargando}<button {id} aria-describedby={ayuda} type="button" class="aj-b" onclick={() => irSeccion('ajustes')}>Ver mi cuenta</button>{/if}
  {/snippet}
  {#if authFde.error}<p class="aj-aviso mal" role="alert">{authFde.error}</p>{/if}
  {#if listo && matriz && authFde.codigoActivo && !authFde.recienVinculado}
    <div class="codigo">
      <CodigoQr {matriz} etiqueta={`Código QR ${authFde.codigoActivo.codigo}`} apagado={vencido} />
      <div><strong>{authFde.codigoActivo.codigo}</strong><span class:rojo={vencido}>{vencido ? 'El código venció' : `Vence en ${tiempoRestante(authFde.segundosRestantes)}`}</span></div>
    </div>
  {/if}
</LineaAjuste>
{#each authFde.dispositivosReales as d (d.id)}
  <LineaAjuste titulo={d.nombre} detalle={`Vinculado el ${new Date(d.vinculado).toLocaleDateString('es-CR')}.`}>
    {#snippet control(id, ayuda)}<button {id} aria-describedby={ayuda} type="button" class="aj-b suelto" onclick={() => void desvincularDispositivoReal(d.id)}>Desvincular</button>{/snippet}
  </LineaAjuste>
{/each}

<style>
  .codigo { display:flex; flex-wrap:wrap; align-items:center; gap:18px 32px; padding:14px 0 8px; }
  strong { display:block; font:700 30px/1.2 var(--mono); letter-spacing:.08em; color:var(--hoy-titulo); overflow-wrap:anywhere; user-select:text; }
  span { font-size:15px; color:var(--txt2); font-variant-numeric:tabular-nums; } .rojo { color:var(--hoy-rojo-texto); }
</style>
