import { invoke } from '@tauri-apps/api/core';
import { sondear } from '$lib/util/sondeo';
import { consultarAccesosAgentes, consultarRegistro, type EstadoAgente, type LlaveAgente } from '$lib/servicios/registroAgentes';
import { abreviarTokens, type ListadoConsumo, type Precios } from '$lib/servicios/consumo';
import { consumoDelDia, resumirConsumo } from '$lib/modulos/ajustes/consumoVistaModelo';
import { servicioCuotas } from '$lib/modulos/cuotas/servicio';
import { cuotasBarra, resumirCuotas, type CuotaCuenta } from './cuotaEstadoModelo';
import { enEscritorio, leerLocal } from './escritorio.svelte';
import { motivoCuotaAgotada, type EstadoLlave } from './armazonModelo';
import { conPlazo } from '$lib/util/conPlazo';
import { textoLlamadas } from './contadorEstadoModelo';

const fecha = new Intl.DateTimeFormat('es-CR', { dateStyle: 'medium' });
const dolares = new Intl.NumberFormat('es-CR', { style: 'currency', currency: 'USD' });

export function usarDatosArmazon() {
  let motor = $state<boolean>();
  let registro = $state.raw<EstadoAgente[]>();
  let consumo = $state<string>();
  let costoHoy = $state<string>();
  let usoHoy = $state.raw<{ listado: ListadoConsumo; precios: Precios }>();
  let cargando = $state(enEscritorio);
  let accesos = $state.raw<LlaveAgente[]>();
  const llaves = $derived(accesos && new Map<string, EstadoLlave>(accesos.map(l => [l.proveedor, l.estado])));
  let cuotasLeidas = $state.raw<ReadonlyMap<string, CuotaCuenta>>(new Map());
  let ahora = $state(Date.now());
  let hoy = $state('');
  $effect(() => {
    if (!enEscritorio) return;
    let vigente = true;
    const detenerEstado = sondear(async () => {
      const dia = fecha.format(Date.now());
      if (vigente) { hoy = dia; ahora = Date.now(); }
      const [estado, listado] = await Promise.allSettled([
        conPlazo(invoke<{ conectado: boolean }>('estado_fiber'), 'El motor no respondió.'),
        conPlazo(invoke<ListadoConsumo>('listar_consumo'), 'El consumo no respondió.'),
      ]);
      if (!vigente) return;
      cargando = false;
      motor = estado.status === 'fulfilled' && estado.value.conectado;
      if (listado.status === 'rejected') { consumo = costoHoy = undefined; usoHoy = undefined; return; }
      let precios: Precios = {};
      try { precios = JSON.parse(leerLocal('castor.consumo.modelos.v1') ?? '{}') ?? {}; } catch { /* Se aplican las tarifas integradas. */ }
      usoHoy = { listado: listado.value, precios };
      const { costo, llamadas, total } = resumirConsumo(consumoDelDia(listado.value.filas, dia), precios);
      const { entrada, salida, cache_lectura, cache_escritura } = total.valores;
      const datos = [costo.disponible ? `≈ ${dolares.format(costo.valor)}${costo.parcial ? ' parcial' : ''}` : textoLlamadas(llamadas)];
      if (entrada != null || salida != null) datos.push(`${abreviarTokens((entrada ?? 0) + (salida ?? 0))} tokens de entrada y salida`);
      if (cache_lectura != null) datos.push(`${abreviarTokens(cache_lectura)} reutilizados`);
      if (cache_escritura != null) datos.push(`${abreviarTokens(cache_escritura)} guardados en caché`);
      costoHoy = datos[0];
      consumo = datos.join(' · ');
    }, 30000, true, true);
    const detenerRegistro = sondear(async () => {
      try {
        const agentes = await consultarRegistro();
        if (vigente) registro = agentes;
      } catch { /* El inventario previo sigue disponible durante un fallo de detección. */ }
    }, 60000);
    const detenerLlaves = sondear(async () => {
      try {
        const leidas = await consultarAccesosAgentes();
        if (vigente) accesos = leidas;
      } catch { if (vigente) accesos = undefined; }
    }, 60000);
    const detenerCuotas = sondear(async () => {
      try {
        const cuentas = await servicioCuotas.listar();
        const leidas = new Map<string, CuotaCuenta>();
        for (const cuenta of cuentas) {
          if (!vigente) return;
          const lectura = await servicioCuotas.consultarEnSegundoPlano(cuenta.proveedor, cuenta.id).catch(() => undefined);
          leidas.set(`${cuenta.proveedor}:${cuenta.id}`, { proveedor: cuenta.proveedor, nombre: cuenta.nombre, lectura });
        }
        if (vigente) cuotasLeidas = leidas;
      } catch { if (vigente) cuotasLeidas = new Map(); }
    }, 300000);
    return () => { vigente = false; detenerEstado(); detenerRegistro(); detenerLlaves(); detenerCuotas(); };
  });
  const cuotas = $derived(resumirCuotas(cuotasLeidas.values(), ahora));
  const barras = $derived(cuotasBarra(cuotasLeidas.values(), ahora));
  return {
    get motor() { return motor; }, get registro() { return registro; }, get cargando() { return cargando; },
    get consumo() { return consumo; }, get costoHoy() { return costoHoy; }, get cuota() { return cuotas.cuota; }, get cuotasBarra() { return barras; }, get llaves() { return llaves; },
    get ahora() { return ahora; },
    get accesos() { return accesos; },
    get usoHoy() { return usoHoy; }, get cuentasCuota() { return cuotasLeidas; },
    actualizarAgentes: (filas: EstadoAgente[] | undefined, leidas: LlaveAgente[] | undefined) => {
      if (filas) registro = filas;
      if (leidas) accesos = leidas;
    },
    cuotaAgotada: (id: string) => motivoCuotaAgotada(cuotasLeidas.get(`${id}:predeterminada`)?.lectura, ahora),
    esHoy: (marca: number) => Number.isFinite(marca) && fecha.format(marca) === hoy,
  };
}
