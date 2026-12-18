// Compara los recibos de Codex exportados por el motor. No ejecuta agentes.
type Uso = { entrada?: number; cache_lectura?: number; cache_escritura?: number };
type Recibo = { agent: string; role: string; uso?: Uso };
type Intento = { receipts: Recibo[] };

function resumen() {
  return { sesiones: 0, sinMedicion: 0, entradaNueva: 0, lecturaCache: 0, escrituraCache: 0 };
}

async function medir(rutas: string[]) {
  const reparaciones = resumen();
  const reintentos = resumen();

  for (const [indice, ruta] of rutas.entries()) {
    const { receipts }: Intento = await Bun.file(ruta).json();
    if (!Array.isArray(receipts)) throw new Error(`El resultado no contiene recibos: ${ruta}`);
    for (const recibo of receipts) {
      if (recibo.agent !== 'codex') continue;
      const grupo = recibo.role === 'reparación' ? reparaciones
        : indice > 0 && recibo.role === 'implementer' ? reintentos : null;
      if (!grupo) continue;
      grupo.sesiones++;
      const entrada = recibo.uso?.entrada;
      if (entrada == null) {
        grupo.sinMedicion++;
        continue;
      }
      grupo.entradaNueva += entrada;
      grupo.lecturaCache += recibo.uso?.cache_lectura ?? 0;
      grupo.escrituraCache += recibo.uso?.cache_escritura ?? 0;
    }
  }

  return { reparaciones, reintentos };
}

function comparar(sin: ReturnType<typeof resumen>, con: ReturnType<typeof resumen>) {
  const total = (grupo: ReturnType<typeof resumen>) => grupo.entradaNueva + grupo.lecturaCache + grupo.escrituraCache;
  const completo = [sin, con].every(grupo => grupo.sesiones > 0 && grupo.sinMedicion === 0);
  const delta = completo ? total(con) - total(sin) : null;
  return {
    sin: { ...sin, entradaTotalMedida: total(sin) },
    con: { ...con, entradaTotalMedida: total(con) },
    diferenciaEntradaTotal: delta,
    conclusion: delta === null ? 'Medición incompleta' : delta < 0 ? 'Bajó' : delta > 0 ? 'Subió' : 'Se mantuvo',
  };
}

const argumentos = Bun.argv.slice(2);
const corte = argumentos.indexOf('--con');
if (corte < 2 || argumentos.length - corte < 3 || new Set(argumentos).size !== argumentos.length) {
  console.error('Uso: bun scripts/medir-relevo.ts INICIAL_SIN REINTENTO_SIN... --con INICIAL_CON REINTENTO_CON...');
  process.exit(2);
}
const sin = await medir(argumentos.slice(0, corte));
const con = await medir(argumentos.slice(corte + 1));
console.log(JSON.stringify({
  reparaciones: comparar(sin.reparaciones, con.reparaciones),
  reintentos: comparar(sin.reintentos, con.reintentos),
}, null, 2));
