import { invoke } from '@tauri-apps/api/core';
import { agrupar, type ListadoConsumo } from '$lib/servicios/consumo';
import { servicioCuotas } from '../cuotas/servicio';
import type { CuentaCuota, Lectura, Proveedor } from '../cuotas/modelo';
import { configurarCupos, type EstadoCupos } from './cupos';
import { estadoCupos, guardarCupos, cuentaCupos, confirmarCupo } from './servicio';
import { presupuestoGasto, importeEditable } from './gasto';

export type VistaCupos = 'cupos' | 'gasto';

/** Reglas, presupuesto y espera por cuenta. Lo comparten Conocimiento y Ajustes. */
export class ControlCupos {
  estado = $state<EstadoCupos | null>(null);
  cuentas = $state<CuentaCuota[]>([]);
  cuentasLeidas = $state(false);
  cuentasCargadas = $state(false);
  consumo = $state.raw<ReturnType<typeof agrupar> | null>(null);
  seleccion = $state('');
  cuenta = $derived(this.cuentas.find(c => `${c.proveedor}:${c.id}` === this.seleccion));
  clave = $state('');
  lectura = $state<Lectura | null>(null);
  recordar = $state(false);
  usarTope = $state(false);
  tope = $state<number | undefined>();
  usarEscalera = $state(false);
  usarGasto = $state(false);
  diarioGasto = $state('');
  invocacionGasto = $state('');
  aceptadoGasto = $state(false);
  modelos = $state<Record<Proveedor, string>>({ codex: '', claude: '', agy: '' });
  confirmado = $state(false);
  ocupado = $state(false);
  error = $state('');
  mensaje = $state('');
  bloqueo = $derived(this.estado?.cuentas[this.clave]?.bloqueo);
  montado = true;
  #guardado = $state<Partial<Record<VistaCupos, string>>>({});

  constructor(private vista: () => VistaCupos) {}

  #firma(vista: VistaCupos) {
    return JSON.stringify(vista === 'cupos'
      ? [this.recordar, this.usarTope, this.usarTope ? this.tope ?? null : null, this.usarEscalera, this.usarEscalera ? { ...this.modelos } : null]
      : [this.usarGasto, ...(this.usarGasto ? [this.diarioGasto, this.invocacionGasto, this.aceptadoGasto] : [])]);
  }
  /** Hay algo escrito que todavía no se guardó. */
  get pendiente() {
    const vista = this.vista();
    return !!this.estado && this.#guardado[vista] !== undefined && this.#guardado[vista] !== this.#firma(vista);
  }
  async ejecutar(f: () => Promise<void>) {
    if (this.ocupado) return;
    this.ocupado = true; this.error = ''; this.mensaje = '';
    try { await f(); } catch (e) { if (this.montado) this.error = String(e); }
    finally { if (this.montado) this.ocupado = false; }
  }
  aplicar(e: EstadoCupos, seccion?: VistaCupos) {
    this.estado = e;
    if (seccion !== 'gasto') {
      this.recordar = e.config.recordar;
      this.usarTope = e.config.diario !== null;
      this.tope = e.config.diario ?? undefined;
      this.usarEscalera = Object.keys(e.config.escalera).length > 0;
      this.modelos = { codex: e.config.escalera.codex?.join(', ') ?? '', claude: e.config.escalera.claude?.join(', ') ?? '', agy: e.config.escalera.agy?.join(', ') ?? '' };
      this.#guardado.cupos = this.#firma('cupos');
    }
    if (seccion !== 'cupos') {
      this.usarGasto = !!e.config.gasto;
      this.diarioGasto = e.config.gasto ? importeEditable(e.config.gasto.diario_centavos) : '';
      this.invocacionGasto = e.config.gasto ? importeEditable(e.config.gasto.invocacion_centavos) : '';
      this.aceptadoGasto = e.config.gasto?.estimacion_aceptada ?? false;
      this.#guardado.gasto = this.#firma('gasto');
    }
  }
  descartar() {
    if (this.estado) this.aplicar(this.estado, this.vista());
    this.error = '';
  }
  async identificar(consultar = false) {
    this.clave = ''; this.lectura = null; this.confirmado = false;
    if (!this.cuenta) return;
    const resultado = await cuentaCupos(this.cuenta.proveedor, this.cuenta.id, consultar);
    if (this.montado) {
      this.clave = resultado.clave; this.estado = resultado.estado; this.lectura = resultado.lectura;
      if (consultar) this.mensaje = 'Consulta terminada. La caché de Cuotas dura cinco minutos; no se inició ninguna tarea.';
    }
  }
  async cargar() {
    const e = await estadoCupos();
    if (this.montado) this.aplicar(e);
  }
  async cargarCuentas() {
    this.cuentasCargadas = true;
    const lista = await servicioCuotas.listar();
    if (!this.montado) return;
    this.cuentasLeidas = true;
    this.cuentas = lista; this.seleccion = lista[0] ? `${lista[0].proveedor}:${lista[0].id}` : '';
    await this.identificar();
  }
  async cargarConsumo() {
    try {
      const listado = await invoke<ListadoConsumo>('listar_consumo');
      if (this.montado) this.consumo = agrupar(listado.filas, 'proveedor');
    } catch {
      if (this.montado) this.consumo = null;
    }
  }
  async guardar() {
    const seccion = this.vista();
    // El servicio recibe el conjunto completo de reglas. Cada formulario guarda su parte.
    const reglas = seccion === 'cupos' ? configurarCupos(this.recordar, this.usarTope, this.tope, this.usarEscalera, this.modelos) : null;
    const presupuesto = seccion === 'gasto' && this.usarGasto ? presupuestoGasto(this.diarioGasto, this.invocacionGasto, this.aceptadoGasto) : undefined;
    const vigente = (await estadoCupos()).config;
    const { gasto, ...cupos } = vigente;
    const gastoGuardado = seccion === 'gasto' ? presupuesto : gasto;
    const e = await guardarCupos({ ...(reglas ?? cupos), ...(gastoGuardado ? { gasto: gastoGuardado } : {}) });
    if (this.montado) { this.aplicar(e, seccion); this.mensaje = 'Configuración guardada para las misiones de todos los proyectos de esta PC.'; }
  }
  async confirmar() {
    if (!this.confirmado || !this.clave) return;
    const e = await confirmarCupo(this.clave);
    if (this.montado) { this.estado = e; this.confirmado = false; this.mensaje = 'Disponibilidad confirmada. Continuá la tarea desde Tareas cuando querás.'; }
  }
  async actualizar() {
    await this.cargar();
    if (this.montado && this.vista() === 'cupos') {
      const [resultado] = await Promise.allSettled([this.cargarCuentas(), this.cargarConsumo()]);
      if (resultado.status === 'rejected') throw resultado.reason;
    }
  }
}
