export type PresupuestoGasto = {
  diario_centavos: number; invocacion_centavos: number; estimacion_aceptada: boolean;
};

function centavos(texto: string): number {
  const partes = /^(\d{1,7})(?:[.,](\d{1,2}))?$/.exec(texto.trim());
  if (!partes) throw new Error('Escribe un importe en USD con hasta dos decimales.');
  const valor = Number(partes[1]) * 100 + Number((partes[2] ?? '').padEnd(2, '0'));
  if (valor < 1 || valor > 100_000_000) throw new Error('El importe debe estar entre 0,01 y 1000000 USD.');
  return valor;
}

export function presupuestoGasto(diario: string, invocacion: string, aceptado: boolean): PresupuestoGasto {
  if (!aceptado) throw new Error('Acepta que Claude aplica un límite estimado que puede superar el importe indicado.');
  const diario_centavos = centavos(diario), invocacion_centavos = centavos(invocacion);
  if (invocacion_centavos > diario_centavos) throw new Error('El importe por invocación no puede superar el diario.');
  return { diario_centavos, invocacion_centavos, estimacion_aceptada: true };
}

export function importeEditable(centavos: number) { return (centavos / 100).toFixed(2); }
export function importeUSD(centavos: number) {
  return `${importeEditable(centavos).replace('.', ',')} USD`;
}
