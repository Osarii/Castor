import type { PasoActividadRust } from '$lib/servicios/vistaFases';
import { leerAgenteTraza, type AgenteTraza } from './trazaAgente';
import { breve, comandoLimpio, etiquetaComando, leerEventos, rutaCorta, type EventoTraza } from './trazaEventos';
import { recortarDetalle as crudo, resumenArchivo, resumenComando } from './trazaResumen';

export interface SpanTraza {
  id: string;
  label: string;
  agente?: AgenteTraza;
  start: number;
  end: number;
  kind: 'agent' | 'model' | 'tool' | 'io';
  status: 'queued' | 'running' | 'ok' | 'error' | 'cached';
  parentId?: string;
  detail?: string;
  tokens?: number;
  attempt?: number;
  crudo?: string;
  resumen?: string;
  comando?: string;
  salida?: string;
}

interface Invocacion {
  id: string;
  agente?: AgenteTraza;
  claves: Map<string, string>;
  pendientes: Set<string>;
  transitorio?: string;
  racha?: { id: string; lineas: number };
  ultimaHerramienta: Map<string, { id: string; firma: string }>;
  duracion?: number;
}

export class AcumuladorTraza {
  private spans = new Map<string, SpanTraza>();
  private invocaciones = new Map<string, Invocacion>();
  private abiertos = new Set<string>();
  private inicioPorTitulo = new Map<string, number>();
  private deltas = new Map<string, string>();
  private origen?: number;
  private tiempo = -1;
  private secuencia = 0;
  private cambio = false;
  private vista: SpanTraza[] = [];

  agregar(pasosNuevos: readonly PasoActividadRust[]) {
    for (const paso of pasosNuevos) this.procesar(paso);
  }

  instantanea(): SpanTraza[] {
    for (const id of this.abiertos) this.actualizar(id, { end: Math.max(this.spans.get(id)!.end, this.tiempo) });
    if (this.cambio) {
      this.vista = [...this.spans.values()];
      this.cambio = false;
    }
    return this.vista;
  }

  private crear(datos: Omit<SpanTraza, 'id' | 'start' | 'end'>, start = this.tiempo) {
    const id = String(++this.secuencia);
    this.spans.set(id, { id, start, end: start, ...datos });
    this.cambio = true;
    return id;
  }

  private actualizar(id: string, cambio: Partial<SpanTraza>) {
    const anterior = this.spans.get(id)!;
    if ((Object.keys(cambio) as (keyof SpanTraza)[]).some(k => anterior[k] !== cambio[k])) {
      this.spans.set(id, { ...anterior, ...cambio });
      this.cambio = true;
    }
  }

  private cerrar(inv: Invocacion, id: string, estado: SpanTraza['status'], fin = this.tiempo) {
    this.actualizar(id, { status: estado, end: Math.max(this.spans.get(id)!.start, fin) });
    inv.pendientes.delete(id);
    this.abiertos.delete(id);
  }

  private transitorio(inv: Invocacion, siguiente?: string) {
    const id = inv.transitorio;
    if (id && id !== siguiente) {
      if (inv.pendientes.has(id)) this.cerrar(inv, id, 'ok');
      inv.transitorio = undefined;
    }
  }

  private invocacion(titulo: string) {
    let inv = this.invocaciones.get(titulo);
    if (inv) return inv;
    const agente = leerAgenteTraza(titulo);
    const label = agente ? 'Invocación del agente' : titulo || 'Invocación';
    const id = this.crear({ label, agente, kind: 'agent', status: 'running' }, this.inicioPorTitulo.get(titulo));
    inv = { id, agente, claves: new Map(), pendientes: new Set(), ultimaHerramienta: new Map() };
    this.invocaciones.set(titulo, inv);
    this.abiertos.add(id);
    return inv;
  }

  private procesar(paso: PasoActividadRust) {
    if (typeof paso.ts === 'number' && Number.isFinite(paso.ts)) {
      this.origen ??= paso.ts - Math.max(0, this.tiempo + 1);
      this.tiempo = Math.max(this.tiempo, paso.ts - this.origen);
    } else this.tiempo++;
    if (paso.tipo === 'bloqueo_sistema' || paso.tipo === 'huella_sistema_no_disponible') {
      this.crear({ label: paso.titulo, kind: 'io', status: paso.fallo ? 'error' : 'ok',
        detail: [paso.ruta, paso.subtitulo].filter(Boolean).join(' · ') });
      return;
    }
    const titulo = paso.titulo;
    if (!this.inicioPorTitulo.has(titulo)) this.inicioPorTitulo.set(titulo, this.tiempo);
    const cuerpo = paso.cuerpo ?? '';
    const eventos = paso.tipo === 'salida' ? leerEventos(cuerpo, paso.id) : null;
    if (eventos?.length === 0) return;
    const inv = this.invocacion(titulo);
    if (paso.tipo === 'salida' && eventos === null) {
      this.mensaje(inv, cuerpo);
      return;
    }
    if (inv.racha) this.transitorio(inv);
    inv.racha = undefined;
    if (eventos) {
      for (const evento of eventos) this.evento(inv, evento, cuerpo);
      return;
    }
    const codigo = paso.codigo_salida;
    const error = paso.fallo || (codigo != null && codigo !== 0);
    if (paso.tipo === 'fin') {
      this.transitorio(inv);
      const estado = error || (codigo == null && Boolean(cuerpo)) || this.spans.get(inv.id)?.status === 'error' ? 'error' : 'ok';
      for (const id of inv.pendientes) this.cerrar(inv, id, estado);
      this.actualizar(inv.id, { detail: breve(cuerpo || paso.subtitulo || undefined)
        ?? (estado === 'error' && codigo ? `código ${codigo}` : this.spans.get(inv.id)?.detail),
        crudo: crudo(cuerpo) ?? this.spans.get(inv.id)?.crudo });
      const duracion = paso.duracion_ms ?? inv.duracion;
      this.cerrar(inv, inv.id, estado, duracion == null ? this.tiempo : this.spans.get(inv.id)!.start + duracion);
      for (const id of inv.claves.values()) this.deltas.delete(id);
      this.invocaciones.delete(titulo);
      this.inicioPorTitulo.delete(titulo);
      return;
    }
    const ruta = paso.ruta ?? undefined;
    const estado = error ? 'error' : paso.en_curso ? 'running' : 'ok';
    const diff = paso.tipo === 'archivo' || paso.cuerpo_tipo === 'diff';
    if (diff) {
      const clave = `archivo:${ruta ?? paso.id}`;
      const lineas = cuerpo.split('\n');
      const primerBloque = lineas.findIndex(l => l.startsWith('@@'));
      const cambios = primerBloque >= 0 ? lineas.slice(primerBloque + 1)
        : lineas.filter(l => !l.startsWith('+++ ') && !l.startsWith('--- '));
      const sumas = cambios.filter(l => l.startsWith('+')).length;
      const restas = cambios.filter(l => l.startsWith('-')).length;
      this.evento(inv, { tipo: 'span', clave, estado, kind: 'io', label: ruta ? `Editó ${ruta}` : 'Editó archivo',
        resumen: resumenArchivo('Editó', rutaCorta(ruta), cuerpo ? sumas : undefined, cuerpo ? restas : undefined),
        detail: `+${sumas} −${restas}`, paralelo: true, duracion: paso.duracion_ms ?? undefined }, cuerpo);
      return;
    }
    const datos = paso.tipo === 'comando' ? { label: etiquetaComando(paso.comando ?? undefined), kind: 'tool' as const }
      : paso.tipo === 'lectura' ? { label: 'Leyó archivo', kind: 'io' as const }
      : paso.tipo === 'edicion' ? { label: 'Editó archivo', kind: 'io' as const }
      : paso.tipo === 'pensamiento' ? { label: 'Razonó', kind: 'model' as const }
      : { label: 'Mensaje del agente', kind: 'io' as const };
    this.evento(inv, { tipo: 'span', clave: `paso:${paso.id}`, estado, ...datos,
      comando: paso.comando ?? undefined, salida: paso.tipo === 'comando' ? cuerpo : undefined,
      resumen: paso.tipo === 'comando' ? resumenComando(comandoLimpio(paso.comando ?? undefined), cuerpo, codigo ?? undefined)
        : paso.tipo === 'lectura' ? resumenArchivo('Leyó', rutaCorta(ruta))
          : paso.tipo === 'edicion' ? resumenArchivo('Editó', rutaCorta(ruta)) : undefined,
      argumento: paso.comando ?? undefined, duracion: paso.duracion_ms ?? undefined,
      detail: error && codigo != null ? `código ${codigo}` : ruta ?? paso.subtitulo ?? (cuerpo || undefined) }, cuerpo);
  }

  private mensaje(inv: Invocacion, cuerpo: string) {
    if (!cuerpo.trim()) return;
    if (!inv.racha) {
      this.transitorio(inv);
      const primera = breve(cuerpo.split('\n')[0]);
      const id = this.crear({ parentId: inv.id, agente: inv.agente, label: '', kind: 'io', status: 'running',
        detail: primera && /^[{\[]/.test(primera) ? 'Salida parcial' : primera });
      inv.racha = { id, lineas: 0 };
      inv.transitorio = id;
      inv.pendientes.add(id);
      this.abiertos.add(id);
    }
    const { id } = inv.racha;
    const lineas = inv.racha.lineas += cuerpo.split('\n').length;
    const previo = this.spans.get(id)?.crudo;
    this.actualizar(id, { label: `Mensaje del agente (${lineas} ${lineas === 1 ? 'línea' : 'líneas'})`,
      crudo: crudo(previo ? `${previo}\n${cuerpo}` : cuerpo) });
  }

  private evento(inv: Invocacion, evento: EventoTraza, cuerpo: string) {
    if (evento.tipo === 'invocacion') {
      this.transitorio(inv);
      if (evento.tokens != null) this.actualizar(inv.id, { tokens: evento.tokens });
      if (evento.duracion != null) inv.duracion = evento.duracion;
      if (cuerpo) this.actualizar(inv.id, { crudo: crudo(cuerpo) });
      if (evento.estado === 'error') this.actualizar(inv.id, { status: 'error', detail: breve(evento.detalle) });
      return;
    }
    let id = inv.claves.get(evento.clave);
    const tardio = id && evento.tipo === 'span' && evento.implicito && !inv.pendientes.has(id);
    if (!tardio && !(evento.tipo === 'span' && evento.paralelo)) this.transitorio(inv, id);
    if (evento.tipo === 'resultado') {
      if (!id) return;
      const span = this.spans.get(id)!;
      const resultado = breve(evento.detalle);
      const detalle = evento.estado === 'ok' && span.kind === 'io' ? span.detail ?? resultado : resultado ?? span.detail;
      this.actualizar(id, { detail: detalle,
        resumen: span.comando ? resumenComando(comandoLimpio(span.comando), evento.detalle) : span.resumen,
        salida: crudo(evento.detalle ?? '') ?? span.salida,
        crudo: crudo(cuerpo) ?? span.crudo });
      this.cerrar(inv, id, evento.estado);
      return;
    }
    const parentId = (evento.padre && inv.claves.get(evento.padre)) || inv.id;
    if (!id) {
      const registraHerramienta = evento.kind === 'tool' || evento.argumento !== undefined;
      const firma = `${evento.label}\n${breve(evento.argumento) ?? ''}`;
      const ultima = registraHerramienta ? inv.ultimaHerramienta.get(parentId) : undefined;
      const previa = ultima && ultima.firma === firma ? this.spans.get(ultima.id) : undefined;
      const attempt = previa?.status === 'error' ? (previa.attempt ?? 1) + 1 : undefined;
      id = this.crear({ parentId, agente: inv.agente, kind: evento.kind, label: evento.label, status: evento.estado, attempt });
      inv.claves.set(evento.clave, id);
      if (registraHerramienta) inv.ultimaHerramienta.set(parentId, { id, firma });
    }
    const span = this.spans.get(id)!;
    if (evento.delta && (this.deltas.get(id)?.length ?? 0) < 200) {
      this.deltas.set(id, ((this.deltas.get(id) ?? '') + evento.delta).slice(0, 200));
    }
    const comando = evento.comando ?? span.comando;
    const salidaFinal = evento.estado !== 'running' && evento.estado !== 'queued' ? evento.salida : undefined;
    const resumen = evento.resumen ?? (comando && (comando !== span.comando || salidaFinal != null || evento.codigo != null)
      ? resumenComando(comandoLimpio(comando), salidaFinal, evento.codigo) : span.resumen);
    this.actualizar(id, { detail: breve(this.deltas.get(id) ?? evento.detail) ?? span.detail, resumen, comando,
      salida: crudo(evento.salida ?? '') ?? span.salida, tokens: evento.tokens ?? span.tokens,
      crudo: crudo(cuerpo) ?? span.crudo });
    if (evento.estado === 'running' || evento.estado === 'queued') {
      if (tardio) {
        if (span.status === 'ok') this.actualizar(id, { end: this.tiempo });
        return;
      }
      this.actualizar(id, { status: evento.estado });
      inv.pendientes.add(id);
      if (evento.estado === 'running') this.abiertos.add(id);
      else this.abiertos.delete(id);
      if (evento.implicito) inv.transitorio = id;
    } else {
      this.cerrar(inv, id, evento.estado, evento.duracion == null ? this.tiempo : span.start + evento.duracion);
    }
  }
}

export function resumenTraza(spans: readonly SpanTraza[]): string {
  let lecturas = 0, comandos = 0, ediciones = 0, fallos = 0, llamadas = 0;
  for (const span of spans) {
    if (span.parentId) llamadas++;
    if (span.label.startsWith('Leyó')) lecturas++;
    if (/^Ejecutó (comando|pruebas)/.test(span.label)) comandos++;
    if (/^(Editó|Escribió)/.test(span.label)) ediciones++;
    if (span.status === 'error') fallos++;
  }
  const partes = [
    lecturas && `${lecturas} ${lecturas === 1 ? 'lectura' : 'lecturas'}`,
    comandos && `${comandos} ${comandos === 1 ? 'comando' : 'comandos'}`,
    ediciones && `${ediciones} ${ediciones === 1 ? 'edición' : 'ediciones'}`,
    fallos && `${fallos} ${fallos === 1 ? 'fallo' : 'fallos'}`,
  ].filter(Boolean);
  return partes.join(' · ') || `${llamadas} ${llamadas === 1 ? 'llamada' : 'llamadas'}`;
}
