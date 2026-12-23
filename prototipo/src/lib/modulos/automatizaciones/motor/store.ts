import { writable, get } from 'svelte/store';
import type { Automatizacion, Cambio, Corrida, EntradaAutomatizacion } from './modelo';
import type { crearCliente } from './servicio';

type Estado = {
  lista: Automatizacion[];
  corridas: Record<string, Corrida[]>;
  errorEscucha: string;
};

export function crearStore(cliente: ReturnType<typeof crearCliente>, entregar: (a: Automatizacion, c: Corrida) => Promise<void>) {
  const estado = writable<Estado>({ lista: [], corridas: {}, errorEscucha: '' });
  let escucha: Promise<() => void> | undefined;
  let lectura = 0;
  let consultada = false;
  const entregadas = new Set<string>();
  const entregando = new Set<string>();
  const borradas = new Set<string>();

  async function listar() {
    const turno = ++lectura;
    const lista = await cliente.listar();
    if (turno === lectura) estado.update(e => ({ ...e, lista }));
    return lista;
  }

  function registrar(id: string, nuevas: Corrida[]) {
    if (borradas.has(id)) return;
    estado.update(e => {
      const porId = new Map((e.corridas[id] ?? []).map(c => [c.id, c]));
      for (const c of nuevas) {
        const anterior = porId.get(c.id);
        if (!anterior || (c.revision ?? 0) > (anterior.revision ?? 0) || ((c.revision ?? 0) === (anterior.revision ?? 0) && (['corriendo', 'espera_aprobacion', 'ejecutando'].includes(anterior.estado) || c.estado !== 'corriendo'))) porId.set(c.id, c);
      }
      const corridas = [...porId.values()].sort((a, b) => b.inicio - a.inicio);
      while (corridas.length > 50) {
        let i = corridas.length - 1;
        while (i >= 0 && ['corriendo', 'espera_aprobacion', 'ejecutando'].includes(corridas[i].estado)) i--;
        if (i < 0) break;
        corridas.splice(i, 1);
      }
      return { ...e, corridas: { ...e.corridas, [id]: corridas } };
    });
  }

  async function cargarCorridas(id: string) {
    registrar(id, await cliente.corridas(id));
  }

  async function recibir({ automatizacion_id: id, corrida }: Cambio) {
    if (corrida.prueba) return;
    registrar(id, [corrida]);
    const terminal = corrida.estado === 'lista' || corrida.estado === 'lista_con_avisos' || corrida.estado === 'error';
    const entregarSalida = terminal && !entregadas.has(corrida.id) && !entregando.has(corrida.id);
    if (!entregarSalida && !consultada) return;
    if (entregarSalida) entregando.add(corrida.id);
    const anterior = get(estado).lista.find(a => a.id === id);
    // El evento no incluye el horario siguiente ni la configuración de salida.
    const actual = await listar().then(lista => lista.find(a => a.id === id)).catch(() => anterior);
    if (!entregarSalida) return;
    try {
      if (actual) {
        await entregar(actual, corrida);
        entregadas.add(corrida.id);
      }
    } finally { entregando.delete(corrida.id); }
  }

  function iniciar() {
    if (!escucha) {
      estado.update(e => ({ ...e, errorEscucha: '' }));
      escucha = cliente.escuchar(cambio => {
        void recibir(cambio).catch(error => console.warn('No se pudo entregar el resultado de la automatización', error));
      }).catch(error => {
        escucha = undefined;
        estado.update(e => ({ ...e, errorEscucha: String(error) }));
        throw error;
      });
    }
    return escucha;
  }

  function actualizar(a: Automatizacion) {
    lectura++;
    estado.update(e => ({
      ...e, lista: e.lista.some(v => v.id === a.id) ? e.lista.map(v => v.id === a.id ? a : v) : [...e.lista, a],
    }));
    return a;
  }

  return {
    subscribe: estado.subscribe,
    iniciar,
    async cargar() {
      consultada = true;
      await listar();
    },
    cargarCorridas,
    async guardar(entrada: EntradaAutomatizacion) { return actualizar(await cliente.guardar(entrada)); },
    async pausar(id: string, pausada: boolean) { return actualizar(await cliente.pausar(id, pausada)); },
    async borrar(id: string) {
      await cliente.borrar(id);
      lectura++;
      borradas.add(id);
      estado.update(e => {
        const { [id]: _, ...corridas } = e.corridas;
        return { ...e, lista: e.lista.filter(a => a.id !== id), corridas };
      });
    },
    async ejecutar(id: string) {
      const corrida = await cliente.ejecutar(id);
      registrar(id, [corrida]);
      return corrida;
    },
    aprobar: cliente.aprobar,
    rechazar: cliente.rechazar,
    cancelar: cliente.cancelar,
  };
}
