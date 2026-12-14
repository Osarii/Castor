<script lang="ts">
  import { onDestroy } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { scrollSuave } from '$lib/ui/movimiento';
  import type { LineaDiff } from '$lib/servicios/vistaCambios';

  interface Props {
    lineas: LineaDiff[];
    antes?: string;
    despues?: string;
    titulo?: string;
    modoInicial?: 'unificado' | 'dividido';
  }

  interface FilaDividida {
    izq: LineaDiff | null;
    der: LineaDiff | null;
  }

  let {
    lineas,
    antes,
    despues,
    titulo = 'Diferencias',
    modoInicial = 'unificado',
  }: Props = $props();

  const obtenerModoInicial = () => modoInicial;
  let modo = $state<'unificado' | 'dividido'>(obtenerModoInicial());
  let copiado = $state<'antes' | 'despues' | null>(null);
  // Dibujar cientos de filas en cada actualización traba la salida en vivo.
  const LIMITE = 120;
  let verTodo = $state(false);
  let temporizador: ReturnType<typeof setTimeout> | null = null;
  onDestroy(() => { if (temporizador) clearTimeout(temporizador); });

  const conteo = $derived.by(() => {
    let agregadas = 0;
    let quitadas = 0;
    for (const l of lineas) {
      if (l.tipo === 'agregada') agregadas += 1;
      else if (l.tipo === 'quitada') quitadas += 1;
    }
    return { agregadas, quitadas };
  });

  const filasDivididas = $derived.by<FilaDividida[]>(() => {
    const filas: FilaDividida[] = [];
    let i = 0;
    while (i < lineas.length) {
      const actual = lineas[i];
      if (actual.tipo === 'igual') {
        filas.push({ izq: actual, der: actual });
        i += 1;
        continue;
      }
      const quitadas: LineaDiff[] = [];
      const agregadas: LineaDiff[] = [];
      while (i < lineas.length && lineas[i].tipo !== 'igual') {
        if (lineas[i].tipo === 'quitada') quitadas.push(lineas[i]);
        else agregadas.push(lineas[i]);
        i += 1;
      }
      const max = Math.max(quitadas.length, agregadas.length);
      for (let k = 0; k < max; k += 1) {
        filas.push({ izq: quitadas[k] ?? null, der: agregadas[k] ?? null });
      }
    }
    return filas;
  });

  async function copiar(lado: 'antes' | 'despues') {
    const texto = lado === 'antes' ? antes : despues;
    if (texto === undefined) return;
    try {
      await navigator.clipboard.writeText(texto);
      copiado = lado;
      if (temporizador) clearTimeout(temporizador);
      temporizador = setTimeout(() => {
        copiado = null;
      }, 1600);
    } catch {
      copiado = null;
    }
  }
</script>

<section class="tarjeta diff-prompt" aria-label={titulo}>
  <header class="encabezado">
    <div class="info">
      <h3>{titulo}</h3>
      <span class="conteo mono" aria-label="Resumen de cambios">
        <span class="mas">+{conteo.agregadas}</span>
        <span class="menos">−{conteo.quitadas}</span>
      </span>
    </div>

    <div class="controles">
      <div class="segmento" role="group" aria-label="Modo de visualización">
        <button
          type="button"
          class="seg-btn"
          class:activo={modo === 'unificado'}
          aria-pressed={modo === 'unificado'}
          onclick={() => (modo = 'unificado')}
        >
          Unificado
        </button>
        <button
          type="button"
          class="seg-btn"
          class:activo={modo === 'dividido'}
          aria-pressed={modo === 'dividido'}
          onclick={() => (modo = 'dividido')}
        >
          Dividido
        </button>
      </div>

      {#if antes !== undefined}
        <button
          type="button"
          class="b chico fantasma"
          onclick={() => copiar('antes')}
          aria-label="Copiar texto anterior"
        >
          {#if copiado === 'antes'}
            <Icono nombre="check" />
            <span>Copiado</span>
          {:else}
            <span>Copiar antes</span>
          {/if}
        </button>
      {/if}

      {#if despues !== undefined}
        <button
          type="button"
          class="b chico fantasma"
          onclick={() => copiar('despues')}
          aria-label="Copiar texto posterior"
        >
          {#if copiado === 'despues'}
            <Icono nombre="check" />
            <span>Copiado</span>
          {:else}
            <span>Copiar después</span>
          {/if}
        </button>
      {/if}
    </div>
  </header>

  {#if lineas.length === 0}
    <div class="vacio-diff">Sin diferencias para mostrar</div>
  {:else if modo === 'unificado'}
    <div class="cuerpo mono" role="region" aria-label="Diferencias en modo unificado" use:scrollSuave>
      {#each verTodo ? lineas : lineas.slice(0, LIMITE) as linea, idx (idx)}
        <div class="linea-u tipo-{linea.tipo}">
          <span class="num">{linea.num_antes ?? ''}</span>
          <span class="num">{linea.num_despues ?? ''}</span>
          <span class="signo" aria-hidden="true">
            {linea.tipo === 'agregada' ? '+' : linea.tipo === 'quitada' ? '−' : ' '}
          </span>
          <span class="texto">{linea.contenido}</span>
        </div>
      {/each}
    </div>
  {:else}
    <div class="cuerpo dividido mono" role="region" aria-label="Diferencias en modo dividido" use:scrollSuave>
      {#each verTodo ? filasDivididas : filasDivididas.slice(0, LIMITE) as fila, idx (idx)}
        <div class="fila-d">
          <div class="celda tipo-{fila.izq?.tipo ?? 'vacia'}">
            <span class="num">{fila.izq?.num_antes ?? ''}</span>
            <span class="signo" aria-hidden="true">
              {fila.izq?.tipo === 'quitada' ? '−' : ' '}
            </span>
            <span class="texto">{fila.izq?.contenido ?? ''}</span>
          </div>
          <div class="celda tipo-{fila.der?.tipo ?? 'vacia'}">
            <span class="num">{fila.der?.num_despues ?? ''}</span>
            <span class="signo" aria-hidden="true">
              {fila.der?.tipo === 'agregada' ? '+' : ' '}
            </span>
            <span class="texto">{fila.der?.contenido ?? ''}</span>
          </div>
        </div>
      {/each}
    </div>
  {/if}
  {#if !verTodo && lineas.length > LIMITE}
    <button type="button" class="b chico fantasma" onclick={() => (verTodo = true)}>Mostrar las {lineas.length} líneas</button>
  {/if}
</section>

<style>
  .diff-prompt {
    background:var(--bg);
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }

  .encabezado {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 8px 12px;
    padding: 8px 12px;
    border-bottom: 1px solid var(--linea);
  }

  .info {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .info h3 {
    margin: 0;
    font-size: var(--f-base);
    font-weight: 600;
    color: var(--txt);
  }

  .conteo {
    display: inline-flex;
    gap: 6px;
    font-size: var(--f-sec);
  }

  .mas {
    color: var(--txt2);
  }

  .menos {
    color: var(--txt2);
  }

  .controles {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .segmento {
    display: inline-flex;
    padding: 2px;
    border-radius: 8px;
    background: var(--campo);
    border: 1px solid var(--linea);
  }

  .seg-btn {
    height: 24px;
    padding: 0 9px;
    border-radius: 6px;
    font-size: var(--f-sec);
    font-weight: 600;
    color: var(--txt3);
  }

  .seg-btn:hover {
    color: var(--txt);
  }

  .seg-btn.activo {
    background: var(--panel-2);
    color: var(--txt);
    box-shadow: inset 0 0 0 1px var(--linea2);
  }

  .cuerpo {
    background: var(--bg);
    contain: paint;
    overscroll-behavior: contain;
    overflow: auto;
    max-height: 420px;
    font-size: 0.75rem;
    line-height: 1.5;
    user-select: text;
  }

  .linea-u {
    display: grid;
    grid-template-columns: 38px 38px 16px minmax(0, 1fr);
    padding: 1px 10px;
    content-visibility: auto;
    contain-intrinsic-size: auto 20px;
  }

  .fila-d {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    border-bottom: 1px solid color-mix(in srgb, var(--linea) 45%, transparent);
    content-visibility: auto;
    contain-intrinsic-size: auto 20px;
  }

  .fila-d:last-child {
    border-bottom: 0;
  }

  .celda {
    display: grid;
    grid-template-columns: 36px 14px minmax(0, 1fr);
    padding: 1px 8px;
    min-width: 0;
  }

  .celda:first-child {
    border-right: 1px solid var(--linea);
  }

  .tipo-agregada {
    background: var(--hover);
  }

  .tipo-agregada .signo {
    color: var(--txt2);
    font-weight: 700;
  }

  .tipo-quitada {
    background: var(--hover);
  }

  .tipo-quitada .signo {
    color: var(--txt2);
    font-weight: 700;
  }

  .tipo-vacia {
    background: color-mix(in srgb, var(--campo) 55%, transparent);
  }

  .num {
    color: var(--txt3);
    text-align: right;
    padding-right: 8px;
    user-select: none;
    opacity: 0.8;
  }

  .signo {
    text-align: center;
    user-select: none;
  }

  .texto {
    white-space: pre-wrap;
    word-break: break-word;
    color: var(--txt);
  }

  .vacio-diff {
    padding: 20px 12px;
    text-align: center;
    color: var(--txt3);
    font-size: var(--f-sec);
  }
</style>
