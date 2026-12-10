<script lang="ts">
  import { relleno } from '$lib/ui/movimiento';
  import type { CuentaCodex } from '$lib/servicios/cuentasCodex';
  import type { Automatizacion, Disparador, EntradaAutomatizacion } from './motor/modelo';
  import { diasSemana, nuevoPaso } from './motor/modelo';
  import PasoAgente from './PasoAgente.svelte';
  import { motor } from './motor/estado';

  let { borrador = $bindable(), automatizacion, proyectos, cuentas, ocupado, error, guardar, ejecutar, pausar, borrar, focusNombre = false }: {
    borrador: EntradaAutomatizacion; automatizacion?: Automatizacion; proyectos: { id: string; nombre: string }[];
    cuentas: CuentaCodex[]; ocupado: boolean; error: string; guardar: () => void; ejecutar: () => void;
    pausar: () => void; borrar: () => void; focusNombre?: boolean;
  } = $props();
  const disparadores = [
    { tipo: 'manual', texto: 'Manual' }, { tipo: 'diario', texto: 'Cada día' }, { tipo: 'semanal', texto: 'Cada semana' },
  ] as const;
  const iniciales = ['L', 'K', 'M', 'J', 'V', 'S', 'D'];
  let confirmar = $state(false);
  let nombre: HTMLInputElement;
  let botonBorrar = $state<HTMLButtonElement>();
  let hora = $state('08:00');
  let dias = $state<number[]>([1]);
  const d = $derived(borrador.disparador);
  const enCurso = $derived(automatizacion && $motor.corridas[automatizacion.id]?.some(c => c.estado === 'corriendo'));
  $effect(() => { if (focusNombre) nombre.focus(); });

  function cambiarDisparador(tipo: Disparador['tipo']) {
    const d = borrador.disparador;
    if (d.tipo !== 'manual') hora = d.hora;
    if (d.tipo === 'semanal') dias = [...d.dias];
    borrador.disparador = tipo === 'manual' ? { tipo } : tipo === 'diario' ? { tipo, hora } : { tipo, hora, dias };
  }

  function alternarDia(d: Extract<Disparador, { tipo: 'semanal' }>, dia: number) {
    d.dias = d.dias.includes(dia) ? d.dias.filter(i => i !== dia) : [...d.dias, dia].sort((a, b) => a - b);
  }

  function mover(desde: number, hasta: number) {
    const pasos = [...borrador.pasos];
    const [paso] = pasos.splice(desde, 1);
    pasos.splice(hasta, 0, paso);
    borrador.pasos = pasos;
  }

  function volverDelBorrado() {
    confirmar = false;
    botonBorrar?.focus();
  }

  function escapeBorrado(formulario: HTMLFormElement) {
    const tecla = (e: KeyboardEvent) => {
      if (e.key !== 'Escape' || !confirmar || ocupado) return;
      e.preventDefault();
      e.stopPropagation();
      volverDelBorrado();
    };
    formulario.addEventListener('keydown', tecla);
    return { destroy: () => formulario.removeEventListener('keydown', tecla) };
  }
</script>

<form novalidate use:escapeBorrado onsubmit={e => { e.preventDefault(); guardar(); }}>
  <fieldset disabled={ocupado}>
    <section class="auto-bloque campos">
      <label class="auto-campo">Nombre<input bind:this={nombre} bind:value={borrador.nombre} required /></label>
      {#if !borrador.id}
        <label class="auto-campo">Proyecto
          <select bind:value={borrador.proyecto_id} required>
            <option value="" disabled>Elige un proyecto</option>
            {#each proyectos as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
          </select>
        </label>
      {:else}
        <p class="auto-meta">Proyecto · {proyectos.find(p => p.id === borrador.proyecto_id)?.nombre ?? 'No disponible'}</p>
      {/if}
    </section>

    <section class="auto-bloque">
      <h3>Disparador</h3>
      <div class="segmentado-vista auto-segmento" role="group" aria-label="Frecuencia">
        {#each disparadores as d (d.tipo)}
          <button type="button" aria-pressed={borrador.disparador.tipo === d.tipo} onclick={() => cambiarDisparador(d.tipo)}>{d.texto}</button>
        {/each}
      </div>
      {#if d.tipo === 'semanal'}
        <div class="auto-controles" role="group" aria-label="Días de la semana">
          {#each diasSemana as dia, i (dia)}
            <button type="button" class="control-vista dia" aria-label={dia} title={dia}
              aria-pressed={d.dias.includes(i + 1)} onclick={() => alternarDia(d, i + 1)}>{iniciales[i]}</button>
          {/each}
        </div>
      {/if}
      {#if d.tipo !== 'manual'}
        <label class="auto-campo hora">Hora local<input type="time" bind:value={d.hora} required /></label>
      {/if}
    </section>

    <section class="auto-bloque">
      <h3>Pasos</h3>
      <ol>
        {#each borrador.pasos as paso, i (paso)}
          <li>
            <PasoAgente bind:paso={borrador.pasos[i]} indice={i} total={borrador.pasos.length}
              {cuentas} {ocupado} {mover} quitar={() => borrador.pasos.splice(i, 1)} />
          </li>
        {/each}
      </ol>
      <button type="button" class="control-vista" disabled={borrador.pasos.length >= 5}
        onclick={() => borrador.pasos.push(nuevoPaso(cuentas.find(c => c.elegida)?.id ?? null))}>Agregar paso</button>
    </section>

    <section class="auto-bloque">
      <h3>Salida</h3>
      <p class="auto-meta">El resumen se guarda en el historial de corridas.</p>
      <label class="casilla"><input type="checkbox" bind:checked={borrador.salida.aviso} /> Avisarme</label>
      <label class="casilla"><input type="checkbox" bind:checked={borrador.salida.chat_proyecto} /> Escribir en el chat del proyecto</label>
    </section>

    <div class="auto-bloque">
      <div class="auto-controles">
        <button type="submit" class="control-vista primaria-vista" use:relleno>{ocupado ? 'Procesando…' : 'Guardar'}</button>
        {#if automatizacion}
          <button type="button" class="control-vista" disabled={enCurso} onclick={ejecutar}>Ejecutar ahora</button>
          <button type="button" class="control-vista" onclick={pausar}>{automatizacion.pausada ? 'Reanudar' : 'Pausar'}</button>
          <button type="button" class="control-vista" bind:this={botonBorrar} aria-expanded={confirmar} onclick={() => confirmar = !confirmar}>Borrar…</button>
        {/if}
      </div>
      {#if confirmar && automatizacion}
        <p>¿Borrar «{automatizacion.nombre}» y su historial?</p>
        <div class="auto-controles">
          <button type="button" class="control-vista auto-peligro" onclick={borrar}>Confirmar borrado</button>
          <button type="button" class="control-vista" onclick={volverDelBorrado}>Conservar</button>
        </div>
      {/if}
      {#if error}<p class="auto-error seleccionable" role="alert">{error}</p>{/if}
    </div>
  </fieldset>
</form>

<style>
  fieldset { min-width:0; margin:0; padding:0; border:0; }
  h3 { margin:0; font-size:13px; }
  p { margin:0; }
  ol { list-style:none; padding:0; margin:0; }
  li + li { border-top:1px solid var(--linea); margin-top:8px; padding-top:10px; }
  .campos { border-top:0; }
  .casilla { display:flex; align-items:center; gap:7px; }
  .casilla input { margin:0; accent-color:var(--boton-pri); }
  .hora { width:fit-content; }
  .dia { min-width:28px; }
  .auto-segmento { justify-self:start; flex-wrap:wrap; }
</style>
