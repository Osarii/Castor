export type Ventana = {
  usedPercent?: number | null;
  windowDurationMins?: number | null;
  resetsAt?: number | null;
};
export type LimitesCodex = { planType?: string | null; primary?: Ventana | null; secondary?: Ventana | null };
export type ConsultaLimites = {
  cargando: boolean;
  error: string;
  lectura: { datos: LimitesCodex; consultadoEn: number } | null;
};

export function presentarVentana(ventana?: Ventana | null, ahora = Date.now()) {
  const usado = ventana?.usedPercent;
  const valido = typeof usado === 'number' && Number.isFinite(usado) && usado >= 0 && usado <= 100;
  const minutos = ventana?.windowDurationMins;
  const segundos = ventana?.resetsAt;
  const fecha = typeof segundos === 'number' && Number.isFinite(segundos) && segundos >= 0
    ? new Date(segundos * 1000) : null;
  const reinicio = fecha && Number.isFinite(fecha.getTime()) ? fecha : null;
  return {
    usado: valido ? usado : null,
    restante: valido ? 100 - usado : null,
    duracion: typeof minutos === 'number' && Number.isFinite(minutos) && minutos > 0
      ? `${minutos.toLocaleString('es')} min` : 'Sin dato',
    reinicio: reinicio ? reinicio.toLocaleString('es') : 'Sin dato',
    reinicioPasado: reinicio !== null && reinicio.getTime() <= ahora
  };
}

export async function consultarLimitesConfirmados(
  estado: ConsultaLimites,
  confirmar: (mensaje: string) => boolean,
  invocar: () => Promise<LimitesCodex>,
  ahora = Date.now
): Promise<void> {
  if (estado.cargando) return;
  if (!confirmar('Esta consulta experimental abrirá el CLI de Codex y consultará al proveedor OpenAI con la cuenta elegida al consultar. ¿Continuar?')) return;
  estado.cargando = true;
  estado.error = '';
  try {
    const datos = await invocar();
    estado.lectura = { datos, consultadoEn: ahora() };
  } catch (error) {
    estado.error = `No se pudieron consultar los límites: ${String(error)}`;
  } finally {
    estado.cargando = false;
  }
}
