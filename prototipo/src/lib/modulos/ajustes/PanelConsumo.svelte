<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import { METRICAS, agrupar, costoEstimado, sumar, tarifaModelo, type FilaConsumo, type ListadoConsumo, type Metrica, type Precios, type Recibo } from '$lib/servicios/consumo';

  let listado = $state<ListadoConsumo>({ filas: [], ilegibles: 0 });
  let precios = $state<Precios>({});
  let modeloEditar = $state('');
  let error = $state('');
  let cargando = $state(false);
  let limites = $state<{ planType?: string; primary?: Ventana; secondary?: Ventana } | null>(null);
  let errorLimites = $state('');
  type Ventana = { usedPercent?: number; windowDurationMins?: number; resetsAt?: number };
  const etiquetas: Record<string, string> = { codex: 'Codex', claude: 'Claude', agy: 'Antigravity', antigravity: 'Antigravity' };
  const roles: Record<string, string> = { implementer: 'Implementador', supervisor: 'Supervisor', auditor: 'Auditor', redactor: 'Redactor', planificador: 'Planificador' };
  const nombres: Record<Metrica, string> = { entrada: 'Entrada', salida: 'Salida', cache_lectura: 'Caché leída', cache_escritura: 'Caché escrita' };
  const grupos = $derived([
    { titulo: 'Por agente', datos: agrupar(listado.filas, 'proveedor') },
    { titulo: 'Por modelo', datos: agrupar(listado.filas, 'modelo') },
    { titulo: 'Por día', datos: agrupar(listado.filas, 'dia') }
  ]);
  const llamadas = $derived(listado.filas.flatMap((fila) => fila.recibos.map((recibo) => ({ fila, recibo })))
    .sort((a, b) => (b.recibo.fecha_ms ?? 0) - (a.recibo.fecha_ms ?? 0)));

  onMount(() => {
    try { precios = JSON.parse(localStorage.getItem('castor.consumo.modelos.v1') ?? '{}'); }
    catch { precios = {}; }
    void actualizar();
    const timer = window.setInterval(() => { if (document.visibilityState === 'visible') void actualizar(); }, 5000);
    return () => window.clearInterval(timer);
  });
  async function actualizar() {
    if (cargando) return;
    cargando = true;
    try { listado = await invoke<ListadoConsumo>('listar_consumo'); error = ''; }
    catch (e) { error = String(e); }
    finally { cargando = false; }
  }
  function ponerPrecio(metrica: Metrica, valor: string) {
    const modelo = modeloEditar.trim();
    if (!modelo) return;
    const nuevo = { ...precios[modelo] };
    if (valor === '') delete nuevo[metrica];
    else if (Number.isFinite(Number(valor)) && Number(valor) >= 0) nuevo[metrica] = Number(valor);
    precios = { ...precios, [modelo]: nuevo };
    try { localStorage.setItem('castor.consumo.modelos.v1', JSON.stringify(precios)); }
    catch { error = 'No se pudieron guardar los precios en este dispositivo.'; }
  }
  function textoMetrica(recibos: Recibo[], metrica: Metrica): string {
    const total = sumar(recibos);
    const valor = total.valores[metrica];
    return valor == null ? 'sin dato' : `${valor.toLocaleString('es')} ${total.faltantes[metrica] ? `(parcial; ${total.faltantes[metrica]} sin dato)` : ''}`;
  }
  function textoCosto(recibos: Recibo[]): string {
    const costo = costoEstimado(recibos, precios);
    return costo.disponible ? `USD ${costo.valor.toFixed(4)}${costo.parcial ? ' (parcial)' : ''}`
      : recibos.some((r) => r.uso) ? 'sin precio' : 'sin dato';
  }
  function motivo(recibo: Recibo): string {
    if (recibo.uso) return '';
    return recibo.exit_code && recibo.exit_code !== 0
      ? 'El CLI terminó con error sin informar uso.'
      : 'El CLI o el registro guardado no informó tokens de esta llamada.';
  }
  async function consultarLimites() {
    errorLimites = ''; limites = null;
    try { limites = await invoke('limites_codex'); }
    catch (e) { errorLimites = String(e); }
  }
  function textoVentana(v?: Ventana | null): string {
    return `${v?.usedPercent == null ? 'sin dato' : `${v.usedPercent}% usado`}; duración ${v?.windowDurationMins ?? 'sin dato'} min; reinicio ${v?.resetsAt ? new Date(v.resetsAt * 1000).toLocaleString('es') : 'sin dato'}`;
  }
</script>

<section aria-labelledby="consumo"><h2 id="consumo">Consumo medido</h2>
  <p>Datos exactos informados por cada CLI. El costo es una estimación a precio de API; las suscripciones no se cobran así.</p>
  {#if cargando}<p role="status">Actualizando consumo…</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
  {#if listado.ilegibles}<p>{listado.ilegibles} archivos de evidencia ilegibles.</p>{/if}

  {#each grupos as seccion}
    <h3>{seccion.titulo}</h3>
    {#each seccion.datos as grupo}
      <div class="grupo"><strong>{etiquetas[grupo.nombre] ?? grupo.nombre}</strong>
        <p>{grupo.recibos.length} llamadas · {METRICAS.map((m) => `${nombres[m]}: ${textoMetrica(grupo.recibos, m)}`).join(' · ')}</p>
        <p>Costo estimado: {textoCosto(grupo.recibos)}</p>
      </div>
    {/each}
  {/each}

  <h3>Por llamada</h3>
  {#each llamadas as { fila, recibo }}
    <div class="grupo">
      <strong>{etiquetas[recibo.agent] ?? recibo.agent} · {roles[recibo.role] ?? recibo.role}</strong>
      <p>{recibo.fecha_ms ? new Date(recibo.fecha_ms).toLocaleString('es') : 'Fecha sin dato'} · {fila.objetivo_titulo ?? 'Corrida directa'}{fila.fase ? ` · ${fila.fase}` : ''}</p>
      <p>Modelo: {recibo.modelo ?? 'sin dato (el CLI no lo informó ni se fijó en la invocación)'}</p>
      <p>{METRICAS.map((m) => `${nombres[m]}: ${recibo.uso?.[m]?.toLocaleString('es') ?? 'sin dato'}`).join(' · ')}</p>
      {#if motivo(recibo)}<p>{motivo(recibo)}</p>{/if}
      <p>Costo estimado: {recibo.uso && !tarifaModelo(recibo.modelo, recibo.fecha_ms, recibo.uso, precios) ? 'sin precio' : textoCosto([recibo])}</p>
    </div>
  {/each}

  <details class="precios"><summary>Editar precios por modelo (opcional)</summary>
    <p>USD por millón de tokens. Escribe el identificador exacto del modelo. Una edición local reemplaza su precio automático.</p>
    <label>Modelo <input value={modeloEditar} oninput={(e) => modeloEditar = e.currentTarget.value} placeholder="ID del modelo" /></label>
    {#if modeloEditar.trim()}
      {#each METRICAS as m}<label>{nombres[m]} <input aria-label={`${modeloEditar} ${nombres[m]}`} type="number" min="0" step="any" value={precios[modeloEditar.trim()]?.[m] ?? tarifaModelo(modeloEditar.trim())?.[m] ?? ''} oninput={(e) => ponerPrecio(m, e.currentTarget.value)} /></label>{/each}
    {/if}
  </details>
  <h3>Límites de suscripción de Codex</h3><p>Consulta experimental a OpenAI a través del CLI de Codex.</p>
  <button class="b" onclick={consultarLimites}>Consultar límites de Codex</button>
  {#if errorLimites}<p role="alert">{errorLimites}</p>{/if}
  {#if limites}<p>Plan: {limites.planType ?? 'sin dato'}</p><p>Ventana principal: {textoVentana(limites.primary)}</p><p>Ventana secundaria: {textoVentana(limites.secondary)}</p>{/if}
</section>

<style>
  section { display: grid; gap: 12px; }
  h2, h3, p { margin: 0; }
  p { color: var(--txt2); }
  .grupo { border-top: 1px solid var(--borde); padding-top: 8px; }
  details { border-top: 1px solid var(--borde); padding-top: 8px; }
  details label { display: inline-grid; gap: 4px; margin: 8px 12px 0 0; }
  input { max-width: 160px; }
</style>
