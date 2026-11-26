<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import { METRICAS, agrupar, costoEstimado, sumar, type FilaConsumo, type ListadoConsumo, type Metrica, type Precios, type Recibo } from '$lib/servicios/consumo';

  let listado = $state<ListadoConsumo>({ filas: [], ilegibles: 0 });
  let precios = $state<Precios>({});
  let moneda = $state('');
  let error = $state('');
  let cargando = $state(false);
  let limites = $state<{ planType?: string; primary?: Ventana; secondary?: Ventana } | null>(null);
  let errorLimites = $state('');
  const proveedores = ['codex', 'claude', 'agy'];
  const etiquetas: Record<string, string> = { codex: 'Codex', claude: 'Claude', agy: 'Antigravity' };
  type Ventana = { usedPercent?: number; windowDurationMins?: number; resetsAt?: number };
  const nombres: Record<Metrica, string> = { entrada: 'Entrada', salida: 'Salida', cache_lectura: 'Caché leída', cache_escritura: 'Caché escrita' };
  const porProveedor = $derived(agrupar(listado.filas, 'proveedor'));
  const porObjetivo = $derived(agrupar(listado.filas, 'objetivo'));
  const porCorrida = $derived(agrupar(listado.filas, 'corrida'));

  onMount(() => {
    try {
      const guardado = JSON.parse(localStorage.getItem('castor.consumo.precios.v1') ?? '{}');
      if (guardado && typeof guardado === 'object') { precios = guardado.precios ?? {}; moneda = guardado.moneda ?? ''; }
    } catch { /* ajustes anteriores ilegibles */ }
    void actualizar();
  });
  async function actualizar() {
    cargando = true; error = '';
    try { listado = await invoke<ListadoConsumo>('listar_consumo'); }
    catch (e) { error = String(e); }
    finally { cargando = false; }
  }
  function guardarPrecios() {
    try { localStorage.setItem('castor.consumo.precios.v1', JSON.stringify({ precios, moneda })); }
    catch { error = 'No se pudieron guardar los precios en este dispositivo.'; }
  }
  function ponerPrecio(proveedor: string, metrica: Metrica, valor: string) {
    const nuevo = { ...precios[proveedor] };
    if (valor === '') delete nuevo[metrica];
    else if (Number.isFinite(Number(valor)) && Number(valor) >= 0) nuevo[metrica] = Number(valor);
    precios = { ...precios, [proveedor]: nuevo };
    guardarPrecios();
  }
  async function consultarLimites() {
    errorLimites = ''; limites = null;
    try { limites = await invoke('limites_codex'); }
    catch (e) { errorLimites = String(e); }
  }
  function textoMetrica(recibos: Recibo[], metrica: Metrica): string {
    const total = sumar(recibos);
    const valor = total.valores[metrica];
    return valor == null ? 'sin dato' : `${valor.toLocaleString('es')} ${total.faltantes[metrica] ? `(parcial; ${total.faltantes[metrica]} sin dato)` : ''}`;
  }
  function textoVentana(v?: Ventana | null): string {
    const uso = v?.usedPercent == null ? 'sin dato' : `${v.usedPercent}% usado`;
    const duracion = v?.windowDurationMins == null ? 'sin dato' : `${v.windowDurationMins} min`;
    const reinicio = v?.resetsAt ? new Date(v.resetsAt * 1000).toLocaleString('es') : 'sin dato';
    return `${uso}; duración ${duracion}; reinicio ${reinicio}`;
  }
  function textoCosto(recibos: Recibo[]): string {
    const costo = costoEstimado(recibos, precios);
    return costo.disponible ? `${costo.valor.toFixed(4)} ${moneda || 'moneda elegida'}${costo.parcial ? ' (parcial)' : ''}` : '';
  }
</script>

<section aria-labelledby="consumo"><h2 id="consumo">Consumo medido</h2>
  <p>Solo invocaciones con evidencia guardada. “Sin dato” indica que el CLI no informó esa métrica.</p>
  <button class="b" onclick={actualizar} disabled={cargando}>{cargando ? 'Actualizando…' : 'Actualizar consumo'}</button>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if listado.ilegibles}<p>{listado.ilegibles} archivos de evidencia ilegibles.</p>{/if}
  <div class="precios"><h3>Precios propios por millón de tokens</h3>
    <label>Moneda <input aria-label="Moneda para la estimación" value={moneda} oninput={(e) => { moneda = e.currentTarget.value; guardarPrecios(); }} placeholder="USD" /></label>
    {#each proveedores as p}<fieldset><legend>{etiquetas[p]}</legend>{#each METRICAS as m}<label>{nombres[m]} <input aria-label={`${etiquetas[p]} ${nombres[m]}`} type="number" min="0" step="any" value={precios[p]?.[m] ?? ''} oninput={(e) => ponerPrecio(p, m, e.currentTarget.value)} /></label>{/each}</fieldset>{/each}
    <p>Estimación según tus precios. Las suscripciones no se cobran así.</p>
  </div>
  <h3>Por proveedor</h3>
  {#each porProveedor as grupo}<div class="grupo"><strong>{etiquetas[grupo.nombre] ?? grupo.nombre}</strong><p>{METRICAS.map((m) => `${nombres[m]}: ${textoMetrica(grupo.recibos, m)}`).join(' · ')}</p>{#if textoCosto(grupo.recibos)}<p>Costo estimado: {textoCosto(grupo.recibos)}</p>{/if}</div>{/each}
  <h3>Por objetivo</h3>
  {#each porObjetivo as grupo}<div class="grupo"><strong>{grupo.nombre}</strong><p>{METRICAS.map((m) => `${nombres[m]}: ${textoMetrica(grupo.recibos, m)}`).join(' · ')}</p>{#if textoCosto(grupo.recibos)}<p>Costo estimado: {textoCosto(grupo.recibos)}</p>{/if}</div>{/each}
  <h3>Por corrida</h3>
  {#each porCorrida.slice(0, 50) as grupo}
    {@const fila = listado.filas.find((f) => f.run_id === grupo.clave)}
    <div class="grupo"><strong>{grupo.nombre}</strong><p>{fila?.objetivo_titulo ?? 'Corrida directa'}{fila?.fase ? ` · Fase ${fila.fase}` : ''}{fila?.fecha ? ` · ${new Date(fila.fecha * 1000).toLocaleString('es')}` : ''}</p><p>{METRICAS.map((m) => `${nombres[m]}: ${textoMetrica(grupo.recibos, m)}`).join(' · ')}</p>{#if textoCosto(grupo.recibos)}<p>Costo estimado: {textoCosto(grupo.recibos)}</p>{/if}</div>
  {/each}
  {#if porCorrida.length > 50}<p>Se muestran 50 de {porCorrida.length} corridas.</p>{/if}
  <h3>Límites de suscripción de Codex</h3><p>Experimental. Consulta a OpenAI a través del CLI de Codex.</p>
  <button class="b" onclick={consultarLimites}>Consultar límites de Codex</button>
  {#if errorLimites}<p role="alert">{errorLimites}</p>{/if}
  {#if limites}<p>Plan: {limites.planType ?? 'sin dato'}</p><p>Ventana principal: {textoVentana(limites.primary)}</p><p>Ventana secundaria: {textoVentana(limites.secondary)}</p>{/if}
  <p>Claude y Antigravity: sin dato; su CLI no lo expone localmente de forma documentada.</p>
</section>

<style>
  section, .precios { display: grid; gap: 12px; }
  h2, h3, p { margin: 0; }
  p { color: var(--txt2); }
  .grupo { border-top: 1px solid var(--borde); padding-top: 8px; }
  fieldset { display: flex; flex-wrap: wrap; gap: 12px; }
  label { display: grid; gap: 4px; }
  input { max-width: 130px; }
</style>
