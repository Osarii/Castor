import { untrack } from 'svelte';
import { authFde } from '$lib/estado/authEscritorio.svelte';
import { servicioObjetivos, type EventoObjetivo } from '$lib/servicios/objetivos';
import { enTauri } from '$lib/util/tauri';

/** Cada lectura de Fiber recorre la bitácora local. Limita las consultas simultáneas. */
export function usarBitacora<T>(tareas: () => readonly { id: string; firma: string }[], resumir: (eventos: EventoObjetivo[]) => T,
  leer: (id: string) => Promise<EventoObjetivo[]> = id => servicioObjetivos.eventos(id)) {
  let datos = $state.raw<Record<string, T>>({});
  let fallos = $state.raw<string[]>([]);
  let cargando = $state(false);
  let intento = $state(0);
  let cuenta: typeof authFde.usuario;
  const firmas = new Map<string, string>();

  $effect(() => {
    const usuario = authFde.usuario;
    const lista = tareas().map(({ id, firma }) => ({ id, firma }));
    void intento;
    let vigente = true;

    untrack(() => {
      if (cuenta !== usuario) {
        datos = {};
        fallos = [];
        firmas.clear();
        cuenta = usuario;
      }
      const pendientes = lista.filter(tarea => firmas.get(tarea.id) !== tarea.firma);
      cargando = enTauri() && pendientes.length > 0;
      if (cargando) void cargar(pendientes, () => vigente);
    });

    return () => { vigente = false; };
  });

  async function cargar(pendientes: { id: string; firma: string }[], vigente: () => boolean) {
    const nuevos = { ...datos };
    const completadas = new Map<string, string>();
    const errores = [];
    for (let inicio = 0; inicio < pendientes.length && vigente(); inicio += 4) {
      const grupo = pendientes.slice(inicio, inicio + 4);
      const resultados = await Promise.allSettled(grupo.map(async tarea => {
        const eventos = await leer(tarea.id);
        if (!Array.isArray(eventos)) throw new Error('Bitácora inválida');
        return resumir(eventos);
      }));
      if (!vigente()) return;
      for (const [i, resultado] of resultados.entries()) {
        const { id, firma } = grupo[i];
        if (resultado.status === 'fulfilled') {
          nuevos[id] = resultado.value;
          completadas.set(id, firma);
        } else errores.push(id);
      }
    }
    if (!vigente()) return;
    for (const [id, firma] of completadas) firmas.set(id, firma);
    datos = nuevos;
    fallos = errores;
    cargando = false;
  }

  return {
    get datos() { return datos; },
    get fallos() { return fallos; },
    get cargando() { return cargando; },
    actualizar() { firmas.clear(); intento++; },
  };
}
