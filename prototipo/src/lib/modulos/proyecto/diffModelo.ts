export type LineaDiff = { numero: number; texto: string; tipo: 'cabecera' | 'contexto' | 'agregada' | 'quitada'; ancla: string };

export function lineasDiff(patch: string): LineaDiff[] {
  let anterior = 0, nueva = 0;
  return patch.split('\n').map((texto, indice) => {
    const cabecera = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/.exec(texto);
    if (cabecera) { anterior = Number(cabecera[1]); nueva = Number(cabecera[2]); return { numero: indice, texto, tipo: 'cabecera' as const, ancla: `h${indice}` }; }
    if (texto.startsWith('+') && !texto.startsWith('+++')) return { numero: nueva++, texto, tipo: 'agregada' as const, ancla: `n${nueva - 1}` };
    if (texto.startsWith('-') && !texto.startsWith('---')) return { numero: anterior++, texto, tipo: 'quitada' as const, ancla: `a${anterior - 1}` };
    if (texto.startsWith(' ') && anterior) { anterior++; return { numero: nueva++, texto, tipo: 'contexto' as const, ancla: `n${nueva - 1}` }; }
    return { numero: indice, texto, tipo: 'cabecera' as const, ancla: `h${indice}` };
  });
}
