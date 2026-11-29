import { leerDatos, MAX_AUTOMATIZACIONES, siguiente, vencer, type Automatizacion, type Frecuencia } from './modelo';

export const CLAVE = 'quimera:automatizaciones:v1';
type EstadoServicio = { lista: Automatizacion[]; error: string };
type Dependencias = {
  leer: () => string | null; guardar: (raw: string) => void;
  exclusivo: <T>(accion: () => Promise<T>) => Promise<T>;
  ahora: () => number; id: () => string;
  continuar: (id: string, solicitud: string) => Promise<string>;
  avisar: (mensaje: string) => void;
  programar: (accion: () => void, ms: number) => ReturnType<typeof setTimeout>;
  cancelar: (id: ReturnType<typeof setTimeout>) => void;
};

export function crearServicio(d: Dependencias) {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let detenida = true;
  const oyentes = new Set<() => void>();
  const estado: EstadoServicio = { lista: [], error: '' };
  function publicar() { for (const f of oyentes) f(); }
  function armar() {
    if (timer !== undefined) d.cancelar(timer);
    timer = undefined;
    if (detenida || estado.error) return;
    const proximas = estado.lista.filter(a => !a.pausada && a.proxima !== null).map(a => a.proxima!);
    if (proximas.length) timer = d.programar(() => { timer = undefined; void revisar(); },
      Math.min(2_147_483_647, Math.max(0, Math.min(...proximas) - d.ahora())));
  }
  async function cambiar<T>(f: (lista: Automatizacion[]) => T): Promise<T> {
    let errorAccion = false;
    try {
      return await d.exclusivo(async () => {
        const lista = leerDatos(d.leer());
        const antes = JSON.stringify(lista);
        let resultado: T;
        try { resultado = f(lista); } catch (e) { errorAccion = true; throw e; }
        const raw = JSON.stringify(lista);
        // La escritura precede siempre al aviso y a cualquier invocación de cuota.
        if (raw !== antes) { leerDatos(raw); d.guardar(raw); }
        estado.lista = lista; estado.error = ''; publicar(); armar();
        return resultado;
      });
    } catch (e) {
      if (!errorAccion) { estado.error = String(e); publicar(); armar(); }
      throw e;
    }
  }
  async function revisar() {
    try {
      const avisos = await cambiar(lista => lista.flatMap(a => vencer(a, d.ahora()) ? [a.titulo] : []));
      if (avisos.length) d.avisar(avisos.length === 1 ? avisos[0] : `${avisos.length} automatizaciones necesitan tu atención.`);
    } catch { /* El error se muestra y se suspende el temporizador hasta reintentar. */ }
  }
  function buscar(lista: Automatizacion[], id: string) {
    const a = lista.find(a => a.id === id);
    if (!a) throw new Error('La automatización ya no existe.');
    return a;
  }
  return {
    estado,
    subscribe(f: (estado: EstadoServicio) => void) { const notificar = () => f(estado); oyentes.add(notificar); notificar(); return () => { oyentes.delete(notificar); }; },
    iniciar() { detenida = false; void revisar(); return () => { detenida = true; armar(); }; },
    revisar,
    async crear(titulo: string, objetivo: string | null, frecuencia: Frecuencia, primera: number) {
      if (!titulo.trim() || titulo.trim().length > 200 || !Number.isFinite(primera) || primera <= d.ahora() ||
        !['una', 'diaria', 'semanal'].includes(frecuencia) || (objetivo !== null && (!objetivo || objetivo.length > 100))) throw new Error('Completa título, objetivo y una fecha futura.');
      await cambiar(lista => {
        if (lista.length >= MAX_AUTOMATIZACIONES) throw new Error('Puedes guardar hasta 100 automatizaciones.');
        lista.push({ id: d.id(), titulo: titulo.trim(), objetivo, frecuencia, primera, proxima: primera, pausada: false, historial: [] });
      });
    },
    async pausar(id: string) { await cambiar(lista => {
      const a = buscar(lista, id); a.pausada = !a.pausada;
      if (!a.pausada && a.proxima !== null) {
        const nueva = siguiente(a, d.ahora());
        a.proxima = nueva === null ? null : Math.max(a.proxima, nueva);
      }
    }); },
    async borrar(id: string) { await cambiar(lista => {
      const a = buscar(lista, id);
      if (a.historial.some(e => e.estado === 'enviada')) throw new Error('Revisa el objetivo antes de borrar una solicitud enviada.');
      lista.splice(lista.indexOf(a), 1);
    }); },
    async ahora(id: string) {
      const titulo = await cambiar(lista => { const a = buscar(lista, id); return vencer(a, d.ahora(), true) ? a.titulo : null; });
      if (titulo) d.avisar(titulo);
    },
    async cerrarSolicitud(id: string, ejecucion: string) {
      await cambiar(lista => {
        const e = buscar(lista, id).historial.find(e => e.id === ejecucion);
        if (e && ['pendiente', 'enviada'].includes(e.estado)) {
          e.estado = 'cerrada'; e.detalle = 'Solicitud cerrada por la persona. No se inició ninguna ejecución adicional.';
        }
      });
    },
    async aprobar(id: string, ejecucion: string) {
      const objetivo = await cambiar(lista => {
        const a = buscar(lista, id), e = a.historial.find(e => e.id === ejecucion);
        if (!a.objetivo || e?.estado !== 'pendiente') throw new Error('Esta solicitud ya fue atendida.');
        e.objetivoEjecucion = d.id();
        e.estado = 'enviada'; e.detalle = 'Envío al motor iniciado. Si se interrumpe, revisa las fases antes de volver a ejecutar.';
        return { origen: a.objetivo, solicitud: e.objetivoEjecucion };
      });
      // Sin reintentos: un cierre entre invocación y respuesta deja evidencia de envío incierto.
      let estado: 'aceptada' | 'error' = 'aceptada', detalle: string;
      try { detalle = await d.continuar(objetivo.origen, objetivo.solicitud); }
      catch (e) { estado = 'error'; detalle = `El motor respondió con un error: ${String(e)}. Revisa el objetivo antes de crear otra solicitud.`; }
      await cambiar(lista => {
        const e = buscar(lista, id).historial.find(e => e.id === ejecucion);
        if (e) { e.estado = estado; e.detalle = detalle.slice(0, 2000); }
      });
    },
  };
}
