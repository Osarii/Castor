<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import SelectorCuentaFase from './SelectorCuentaFase.svelte';
  import { cuentasElegibles, cuentasFasesParaEnvio, cuentasParaReparto, NOMBRE_PROVEEDOR, proveedorDeAgente, type CuentasPorProveedor } from './cuentasFaseModelo';
  import { servicioCuentasCodex, crearServicioCuentasAgente, type CuentaCodex } from '$lib/servicios/cuentasCodex';
  import {
    planificarFases,
    type AreaFasePrevista,
    type FasePrevista,
  } from '$lib/servicios/vistaFases';

  let {
    prompt,
    repo = '',
    agente = 'codex',
    onCrear,
    concurrenciaMaximaFases = 1,
    repartirCuentas = false,
    cuentasFases = $bindable({}),
  }: {
    prompt: string;
    repo?: string;
    /** Agente implementador: define de qué proveedor se listan las cuentas. */
    agente?: string;
    onCrear?: (opciones: { cuentasFases: Record<string, string>; cuentasReparto?: Record<string, string[]>; concurrenciaMaximaFases: number; repartirCuentas: boolean }) => Promise<void>;
    concurrenciaMaximaFases?: number;
    repartirCuentas?: boolean;
    /** Cuenta explícita por id de fase; ausente = automática. */
    cuentasFases?: Record<string, string>;
  } = $props();

  const proveedor = $derived(proveedorDeAgente(agente));
  let todasCuentas = $state<Partial<CuentasPorProveedor>>({});
  let errorCuentas = $state('');
  let cargandoCuentas = $state(false);
  const elegibles = $derived<CuentaCodex[]>(proveedor ? cuentasElegibles(proveedor, todasCuentas) : []);

  async function cargarCuentas(p: 'codex' | 'claude' | 'agy') {
    errorCuentas = '';
    cargandoCuentas = true;
    try {
      const lista = p === 'codex' ? await servicioCuentasCodex.listar() : await crearServicioCuentasAgente(p).listar();
      todasCuentas = { ...todasCuentas, [p]: lista };
      // Una cuenta que ya no existe no se envía.
      const validas = new Set(lista.map((c) => c.id));
      cuentasFases = Object.fromEntries(Object.entries(cuentasFases).filter(([, id]) => validas.has(id)));
    } catch {
      todasCuentas = { ...todasCuentas, [p]: [] };
      errorCuentas = 'No se pudieron cargar las cuentas. Vuelve a abrir este panel para intentarlo de nuevo.';
    } finally {
      cargandoCuentas = false;
    }
  }
  $effect(() => { if (proveedor && !todasCuentas[proveedor]) void cargarCuentas(proveedor); });

  let cuentaPlanificacion = $state('');
  let confirmado = $state(false);
  $effect(() => { proveedor; cuentaPlanificacion = ''; confirmado = false; });
  $effect(() => { prompt; repo; confirmado = false; });
  let cargando = $state(false);
  let error = $state<string | null>(null);
  let fases = $state<FasePrevista[]>([]);
  let consultado = $state(false);
  let creando = $state(false);
  let errorCrear = $state('');

  const ETIQUETA_AREA: Record<AreaFasePrevista, string> = {
    backend: 'Backend',
    frontend: 'Frontend',
    pruebas: 'Pruebas',
    docs: 'Documentación',
    datos: 'Datos',
    otro: 'Otro',
  };

  async function detallar() {
    if (cargando || !proveedor || !cuentaPlanificacion || !confirmado) return;
    const texto = prompt.trim();
    if (!texto) return;
    cargando = true;
    error = null;
    try {
      const resultado = await planificarFases(texto, repo.trim(), proveedor, cuentaPlanificacion, confirmado);
      fases = Array.isArray(resultado) ? resultado : [];
      consultado = true;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      cargando = false;
    }
  }

  async function crearObjetivo() {
    if (creando) return;
    errorCrear = '';
    const concurrencia = Number(concurrenciaMaximaFases);
    if (!onCrear || !Number.isInteger(concurrencia) || concurrencia < 1 || concurrencia > 4) {
      errorCrear = 'Configura una concurrencia entre 1 y 4.';
      return;
    }
    if (repartirCuentas && proveedor && !todasCuentas[proveedor]) await cargarCuentas(proveedor);
    if (repartirCuentas && proveedor && errorCuentas) {
      errorCrear = errorCuentas;
      return;
    }
    creando = true;
    try {
      const opciones = {
        concurrenciaMaximaFases: concurrencia,
        repartirCuentas,
        cuentasFases: cuentasFasesParaEnvio(cuentasFases, fases.map((fase) => fase.id)),
        cuentasReparto: repartirCuentas ? cuentasParaReparto(todasCuentas) : undefined,
      };
      await onCrear?.(opciones);
    } catch (e) {
      errorCrear = e instanceof Error ? e.message : String(e);
    } finally {
      creando = false;
    }
  }
</script>

<div class="fases-previstas">
  {#if proveedor}
    <label>Cuenta para planificar
      <select bind:value={cuentaPlanificacion} disabled={cargando || creando || cargandoCuentas} onchange={() => (confirmado = false)}>
        <option value="">Elige una cuenta de {NOMBRE_PROVEEDOR[proveedor]}</option>
        {#each elegibles as cuenta (cuenta.id)}<option value={cuenta.id}>{cuenta.nombre}</option>{/each}
      </select>
    </label>
    <label><input type="checkbox" bind:checked={confirmado} disabled={cargando || creando} /> Autorizo planificar con esta cuenta y consumir cuota.</label>
  {/if}
  {#if errorCuentas}<p class="fp-error" role="alert">{errorCuentas}</p>{/if}
  <div class="fp-cab">
    <button
      type="button"
      class="btn-detallar"
      disabled={cargando || creando || !prompt.trim() || !proveedor || !cuentaPlanificacion || !confirmado}
      onclick={() => void detallar()}
    >
      <Icono nombre={cargando ? 'girando' : 'nodo'} clase={cargando ? 'gira' : ''} />
      <span>{cargando ? 'Analizando fases…' : 'Detallar en fases'}</span>
    </button>
    {#if fases.length > 0}
      <span class="fp-nota">Vista informativa: no modifica la ejecución actual.</span>
    {/if}
  </div>

  {#if error}
    <div transition:suave|global class="fp-error" role="alert">
      <Icono nombre="alerta" />
      <span>No se pudo detallar el plan en fases: {error}</span>
    </div>
  {/if}

  {#if fases.length > 0}
    {#if errorCrear}<p transition:suave|global class="fp-error" role="alert">No se pudo crear el objetivo: {errorCrear}</p>{/if}
    <ol class="fp-lista" aria-label="Fases previstas">
      {#each fases as fase, i (fase.id || i)}
        <li class="fp-item">
          <div class="fp-item-cab">
            <div class="fp-tit">
              <strong class="fp-nombre">Fase {i + 1} · {fase.titulo}</strong>
              <span class="fp-area mono">{ETIQUETA_AREA[fase.area] ?? fase.area}</span>
            </div>
            <span class="fp-estado mono">Pendiente</span>
          </div>
          <p class="fp-detalle">{fase.detalle}</p>
          {#if fase.archivos?.length > 0}
            <div class="fp-archivos">
              {#each fase.archivos as archivo (archivo)}
                <span class="fp-archivo mono">{archivo}</span>
              {/each}
            </div>
          {/if}
          {#if proveedor}
            <SelectorCuentaFase
              fase={String(i + 1)}
              proveedor={NOMBRE_PROVEEDOR[proveedor]}
              cuentas={elegibles}
              bind:cuenta={cuentasFases[fase.id]}
              deshabilitado={cargando || creando || cargandoCuentas}
            />
          {/if}
        </li>
      {/each}
    </ol>
    <button type="button" class="btn-detallar" disabled={creando || cargando || cargandoCuentas} onclick={() => void crearObjetivo()}>
      <Icono nombre={creando ? 'girando' : 'nodo'} clase={creando ? 'gira' : ''} />
      <span>{creando ? 'Creando objetivo…' : 'Crear objetivo con estas fases'}</span>
    </button>
  {:else if consultado && !cargando && !error}
    <p class="fp-vacio">No se sugirieron fases adicionales para este objetivo.</p>
  {/if}
</div>

<style>
  .fases-previstas {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
    border-radius: var(--r-md);
    border: 1px solid var(--linea);
    background: var(--panel);
  }
  .fp-cab {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }
  .btn-detallar {
    min-height: 36px;
    padding: 6px 12px;
    border-radius: 8px;
    background: var(--campo);
    border: 1px solid var(--linea2);
    color: var(--txt);
    font-weight: 600;
    font-size: 0.78125rem;
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .btn-detallar:hover:not(:disabled) {
    background: var(--hover);
  }
  .btn-detallar:disabled {
    opacity: 0.6;
  }
  .fp-nota {
    font-size: 0.71875rem;
    color: var(--txt3);
  }
  .fp-error {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px 10px;
    border-radius: var(--r-sm);
    background: var(--rojof);
    color: var(--rojo);
    font-size: 0.78125rem;
  }
  .fp-lista {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 8px;
  }
  .fp-item {
    background: var(--superficie);
    border: 1px solid var(--linea);
    border-radius: var(--r-sm);
    padding: 10px 12px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .fp-item-cab {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
  }
  .fp-tit {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .fp-nombre {
    font-size: 0.8125rem;
    color: var(--txt);
  }
  .fp-area {
    font-size: 0.65625rem;
    font-weight: 600;
    padding: 2px 7px;
    border-radius: 99px;
    background: var(--prif);
    color: var(--pri-t);
  }
  .fp-estado {
    font-size: 0.6875rem;
    font-weight: 600;
    padding: 2px 8px;
    border-radius: 99px;
    background: var(--hover);
    color: var(--txt2);
  }
  .fp-detalle {
    margin: 0;
    font-size: 0.78125rem;
    color: var(--txt2);
    line-height: 1.45;
  }
  .fp-archivos {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .fp-archivo {
    font-size: 0.6875rem;
    color: var(--txt2);
    background: var(--bg);
    border: 1px solid var(--linea);
    border-radius: 6px;
    padding: 2px 6px;
  }
  .fp-vacio {
    margin: 0;
    font-size: 0.78125rem;
    color: var(--txt3);
  }
</style>
