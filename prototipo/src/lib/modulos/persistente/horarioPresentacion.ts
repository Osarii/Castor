import type { VentanaUtc } from '$lib/servicios/objetivos';

export const DIAS_ISO = ['lunes', 'martes', 'miércoles', 'jueves', 'viernes', 'sábado', 'domingo'];

export function parsearHoraUtc(valor: string): number {
  if (!/^([01]\d|2[0-3]):[0-5]\d$/.test(valor)) {
    throw new Error('Completa inicio y fin en UTC con horas válidas (HH:mm, de 00:00 a 23:59).');
  }
  const [hora, minuto] = valor.split(':').map(Number);
  return hora * 60 + minuto;
}

function validarVentana(ventana: VentanaUtc): void {
  if (![ventana.inicio, ventana.fin].every((v) => Number.isInteger(v) && v >= 0 && v <= 1439)) {
    throw new Error('Inicio y fin deben ser minutos UTC válidos, de 0 a 1439.');
  }
  if (ventana.inicio === ventana.fin) throw new Error('La hora de inicio debe ser distinta de la hora de fin.');
  if (!Array.isArray(ventana.dias) || ventana.dias.length > 7 ||
    ventana.dias.some((d) => !Number.isInteger(d) || d < 1 || d > 7) ||
    new Set(ventana.dias).size !== ventana.dias.length) {
    throw new Error('Selecciona días ISO válidos (1 a 7), sin repetir; ninguno significa todos los días.');
  }
}

function calendarioValido(valor: string): boolean {
  const fecha = valor.slice(0, 10);
  const dia = new Date(`${fecha}T00:00:00Z`);
  return Number.isFinite(dia.getTime()) && dia.toISOString().slice(0, 10) === fecha;
}

export function vencimientoLocalAUtc(valor: string): string | undefined {
  if (valor === '') return undefined;
  const fecha = new Date(valor);
  if (!/^\d{4}-\d{2}-\d{2}T([01]\d|2[0-3]):[0-5]\d$/.test(valor) ||
    !calendarioValido(valor) || !Number.isFinite(fecha.getTime()) ||
    fecha.getFullYear() !== Number(valor.slice(0, 4)) || fecha.getMonth() + 1 !== Number(valor.slice(5, 7)) ||
    fecha.getDate() !== Number(valor.slice(8, 10)) ||
    fecha.getHours() !== Number(valor.slice(11, 13)) || fecha.getMinutes() !== Number(valor.slice(14, 16))) {
    throw new Error('Indica una fecha y hora local de vencimiento válida y completa, o deja el campo vacío.');
  }
  return fecha.toISOString();
}

export function validarHorarioFormulario(habilitarVentana: boolean, inicio: string, fin: string, dias: number[], venceEn: string) {
  const ventanas_utc: VentanaUtc[] = [];
  if (habilitarVentana) {
    const ventana = { inicio: parsearHoraUtc(inicio), fin: parsearHoraUtc(fin), dias: [...dias] };
    validarVentana(ventana);
    ventanas_utc.push(ventana);
  }
  return { ventanas_utc, vence_en: vencimientoLocalAUtc(venceEn) };
}

function hora(minutos: number): string {
  return `${String(Math.floor(minutos / 60)).padStart(2, '0')}:${String(minutos % 60).padStart(2, '0')}`;
}

export function presentarVentanas(ventanas: unknown): string[] {
  if (ventanas === undefined || (Array.isArray(ventanas) && ventanas.length === 0)) {
    return ['Sin restricción horaria'];
  }
  if (!Array.isArray(ventanas)) return ['Horario guardado inválido; no se puede interpretar como una ventana utilizable.'];
  return ventanas.map((ventana) => {
    try {
      validarVentana(ventana);
      const dias = ventana.dias.length ? ventana.dias.map((d: number) => DIAS_ISO[d - 1]).join(', ') : 'Todos los días';
      return `${dias}: ${hora(ventana.inicio)}–${hora(ventana.fin)} UTC${ventana.inicio > ventana.fin
        ? ' (termina al día siguiente; corresponde al día de inicio)' : ''}`;
    } catch {
      return 'Ventana guardada inválida; no se puede interpretar como un horario utilizable.';
    }
  });
}

export function presentarVencimiento(valor: unknown): { local: string; utc: string } | null {
  if (typeof valor !== 'string' ||
    !/^\d{4}-\d{2}-\d{2}T([01]\d|2[0-3]):[0-5]\d(?::[0-5]\d(?:\.\d+)?)?(?:Z|[+-]([01]\d|2[0-3]):[0-5]\d)$/.test(valor) ||
    !calendarioValido(valor)) return null;
  const fecha = new Date(valor);
  if (!Number.isFinite(fecha.getTime())) return null;
  return {
    local: new Intl.DateTimeFormat('es-CR', { dateStyle: 'long', timeStyle: 'long' }).format(fecha),
    utc: fecha.toISOString(),
  };
}
