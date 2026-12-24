import { abrirTerminalHumana } from '$lib/modulos/terminal/servicio';
import { nav, buscarProyecto, chats } from '$lib/estado';
import { crearServicioCuentasAgente, type CuentaCodex, type EstadoCuentaCodex, type ServicioCuentasAgente } from '$lib/servicios/cuentasCodex';
import { nombres, type Proveedor } from '$lib/modulos/cuotas/modelo';
import { servicioCuotas } from '$lib/modulos/cuotas/servicio';
import { etiquetaSesion } from './cuentaEstado';

/** Cuentas de un proveedor: leerlas, agregarlas, entrar, comprobar, elegir y eliminar. */
export class ControlCuentas {
  cuentas = $state<CuentaCodex[]>([]);
  ocupado = $state(false);
  cargado = $state(false);
  error = $state('');
  aviso = $state('');
  esperando = $state<string[]>([]);
  tokens = $state<Record<string, string>>({});
  readonly nombre: string;

  constructor(readonly proveedor: Proveedor, private servicio: ServicioCuentasAgente = crearServicioCuentasAgente(proveedor)) {
    this.nombre = nombres[proveedor];
  }

  async #refrescar() {
    this.cuentas = await this.servicio.listar();
    this.cargado = true;
  }
  async #ejecutar(accion: () => Promise<void>, fallo: string) {
    this.ocupado = true; this.error = ''; this.aviso = '';
    try { await accion(); } catch { this.error = fallo; } finally { this.ocupado = false; }
  }
  #aplicar(id: string, estado: EstadoCuentaCodex) { this.cuentas = this.cuentas.map(c => c.id === id ? { ...c, ...estado } : c); }
  /** Al confirmar la sesión, la cuota de esa cuenta se vuelve a leer. */
  #entro(id: string) {
    this.esperando = this.esperando.filter(e => e !== id);
    void servicioCuotas.consultar(this.proveedor, id).catch(() => {});
  }
  #esperar(id: string) { this.esperando = [...new Set([...this.esperando, id])]; }

  estado(cuenta: CuentaCodex) {
    if (this.proveedor === 'agy' && cuenta.estado_sesion === 'no_comprobable') return 'Sesión por comprobar';
    if (this.proveedor === 'agy' && cuenta.estado_sesion === 'error_de_ejecucion') return cuenta.detalle;
    return etiquetaSesion(cuenta);
  }
  instruccion(cuenta: CuentaCodex) {
    if (this.proveedor === 'agy') return 'Se abrió una Terminal nueva. Terminá de entrar ahí, volvé a Quimera y tocá «Comprobar».';
    if (this.proveedor === 'claude' && !cuenta.predeterminada) return 'Se abrió la terminal con «claude setup-token». Entrá en el navegador, copiá el token que aparece en la terminal y pegalo acá abajo.';
    return `Se abrió la terminal para entrar a ${this.nombre}. Entrá en el navegador y después tocá «Comprobar».`;
  }

  cargar() { return this.#ejecutar(() => this.#refrescar(), `No se pudieron leer las cuentas de ${this.nombre}. Revisá que Quimera esté actualizado y tocá «Actualizar».`); }

  crear(nombre: string) {
    return this.#ejecutar(async () => {
      const cuenta = await this.servicio.crear(nombre);
      this.cuentas = [...this.cuentas, cuenta];
      this.aviso = `Cuenta «${cuenta.nombre}» creada. Tocá «Iniciar sesión» para conectarla.`;
    }, 'No se pudo crear la cuenta. Usá un nombre con letras o números, de hasta 32, que no esté repetido.');
  }

  async abrirTerminal(e: Event, cuenta: CuentaCodex, iniciarSesion = false) {
    try {
      const repo = nav.proyecto ? buscarProyecto(nav.proyecto)?.repo || chats.contextos[nav.proyecto]?.repo : undefined;
      await abrirTerminalHumana(e, { repo, proveedor: this.proveedor, cuenta: cuenta.id, nombreCuenta: cuenta.nombre, iniciarSesion });
      if (iniciarSesion) this.#esperar(cuenta.id);
    } catch (error) { this.error = String(error); }
  }

  iniciar(e: Event, cuenta: CuentaCodex) {
    if (!e.isTrusted) return;
    if (this.proveedor !== 'agy') return this.abrirTerminal(e, cuenta, true);
    return this.#ejecutar(async () => {
      await this.servicio.iniciarSesion(cuenta.id);
      this.#esperar(cuenta.id);
    }, `No se pudo abrir el inicio de sesión. Revisá que ${this.nombre} y Terminal estén disponibles.`);
  }

  guardarToken(cuenta: CuentaCodex) {
    const token = this.tokens[cuenta.id] ?? '';
    if (!token.trim()) { this.error = 'Pegá el token que mostró la terminal.'; return; }
    return this.#ejecutar(async () => {
      const estado = await this.servicio.guardarToken(cuenta.id, token);
      this.tokens = { ...this.tokens, [cuenta.id]: '' };
      this.#aplicar(cuenta.id, estado);
      if (estado.sesion_iniciada) this.#entro(cuenta.id);
      this.aviso = estado.sesion_iniciada ? `Token guardado. «${cuenta.nombre}» quedó conectada.` : `Token guardado, pero Claude no confirmó la sesión: ${estado.detalle}`;
    }, 'No se pudo guardar el token. Copialo completo de la terminal y probá otra vez.');
  }

  comprobar(cuenta: CuentaCodex) {
    return this.#ejecutar(async () => {
      let estado: EstadoCuentaCodex;
      if (this.proveedor === 'codex') {
        // Codex vuelve a leer todas: así se nota si dos perfiles son la misma cuenta.
        await this.#refrescar();
        const actual = this.cuentas.find(c => c.id === cuenta.id);
        if (!actual) return;
        estado = actual;
      } else {
        estado = await this.servicio.estado(cuenta.id);
        this.#aplicar(cuenta.id, estado);
      }
      if (estado.sesion_iniciada) this.#entro(cuenta.id);
      this.aviso = estado.sesion_iniciada ? `Sesión iniciada en «${cuenta.nombre}».` : estado.detalle || etiquetaSesion(estado);
    }, `No se pudo comprobar la sesión de ${this.nombre}. Revisá que esté instalado y tocá «Comprobar» otra vez.`);
  }

  elegir(cuenta: CuentaCodex) {
    return this.#ejecutar(async () => {
      await this.servicio.elegir(cuenta.id);
      this.cuentas = this.cuentas.map(c => ({ ...c, elegida: c.id === cuenta.id }));
      this.aviso = `Los objetivos nuevos de ${this.nombre} van a usar «${cuenta.nombre}».`;
    }, 'No se pudo elegir la cuenta. Tocá «Actualizar» y probá otra vez.');
  }

  eliminar(cuenta: CuentaCodex) {
    if (cuenta.predeterminada || !window.confirm(`¿Eliminar la cuenta «${cuenta.nombre}» y su sesión guardada? Esta acción no se puede deshacer.`)) return;
    return this.#ejecutar(async () => {
      await this.servicio.eliminar(cuenta.id);
      this.cuentas = this.cuentas.filter(c => c.id !== cuenta.id);
      this.esperando = this.esperando.filter(id => id !== cuenta.id);
      this.aviso = `Cuenta «${cuenta.nombre}» eliminada.`;
      try { await this.#refrescar(); }
      catch { this.error = 'La cuenta se eliminó, pero no se pudo actualizar la lista. Tocá «Actualizar».'; }
    }, 'No se pudo eliminar la cuenta. Tocá «Actualizar» para ver si sigue ahí.');
  }
}
