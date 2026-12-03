function breve(texto: string) {
  const limpio = texto.trim().replace(/\s+/g, ' ');
  return limpio.length > 120 ? `${limpio.slice(0, 119)}…` : limpio;
}
const citar = (texto: string) => `«${breve(texto)}»`;

export function resumenArchivo(accion: string, ruta?: string, agregadas?: number, quitadas?: number) {
  const archivo = ruta ? citar(ruta) : 'un archivo';
  const cambios = agregadas != null && quitadas != null ? ` (+${agregadas} −${quitadas})` : '';
  return `${accion} ${archivo}${cambios}`;
}

function argumentosSimples(comando: string) {
  // shortcut: reconoce comandos simples, ampliar si el registro entrega argumentos estructurados.
  if (comando.length > 512 || /[\r\n]/.test(comando)) return [];
  const patron = /(?:^|\s+)('([^']*)'|"([^"$`\\]*)"|([^\s'";&|<>()$`\\*?{}]+))/gy;
  const args: string[] = [];
  const entrada = comando.trim();
  while (patron.lastIndex < entrada.length) {
    const parte = patron.exec(entrada);
    if (!parte) return [];
    args.push(parte[2] ?? parte[3] ?? parte[4]);
  }
  return args;
}

function resumenBusqueda(args: string[], salida: string, ripgrep: boolean) {
  const terminos: string[] = [];
  const rutas: string[] = [];
  for (let i = 0; i < args.length; i++) {
    const arg = args[i];
    if (arg === '-e' || arg === '--regexp') {
      if (!args[i + 1]) return 'Buscó texto';
      terminos.push(args[++i]);
    } else if (arg === '-g' || arg === '--glob') {
      if (!args[++i]) return 'Buscó texto';
    } else if (/^-[rinwFSsvUH]+$|^--(?:stats|no-heading|line-number|fixed-strings|hidden|ignore-case|smart-case|color=never)$/.test(arg)) {
      continue;
    } else if (arg.startsWith('-')) {
      return arg === '--files' ? 'Listó archivos' : 'Buscó texto';
    } else if (!terminos.length) terminos.push(arg);
    else rutas.push(arg);
  }
  if (!terminos.length) return 'Buscó texto';
  const estadisticas = ripgrep && args.includes('--stats')
    ? salida.match(/^(\d+) matches\r?\n\d+ matched lines\r?\n\d+ files contained matches\r?\n(\d+) files searched$/m)
    : null;
  const coincidencias = estadisticas?.[1];
  const archivos = estadisticas?.[2];
  const consulta = terminos.slice(0, 2).map(citar).join(' y ');
  const alcance = archivos == null ? '' : ` en ${archivos} ${archivos === '1' ? 'archivo' : 'archivos'}`;
  const ubicacion = rutas.length && rutas.length <= 2 ? ` ${archivos == null ? 'en' : 'de'} ${rutas.map(citar).join(' y ')}` : '';
  let total = coincidencias == null ? '' : ` (${coincidencias} ${coincidencias === '1' ? 'coincidencia' : 'coincidencias'})`;
  if (!estadisticas && ripgrep && args.some(a => /^-[rinwFSsvUH]*n[rniwFSsvUH]*$|^--line-number$/.test(a))) {
    const filas = salida.trimEnd().split('\n');
    if (filas.every(fila => /^[^:\n]+:\d+:/.test(fila))) {
      total = ` (${filas.length} ${filas.length === 1 ? 'línea coincidente' : 'líneas coincidentes'})`;
    }
  }
  return breve(`Buscó ${consulta}${alcance}${ubicacion}${total}`);
}

export function resumenComando(comando = '', salida = '', codigo?: number) {
  const [programa, ...args] = argumentosSimples(comando);
  let resumen = 'Ejecutó un comando';
  const esPrueba = /^(?:pytest|jest|vitest)$/.test(programa)
    || /^(?:bun|cargo|go|npm|pnpm|yarn)$/.test(programa) && args[0] === 'test'
    || programa === 'bun' && args[0] === 'run' && args[1] === 'test'
    || programa === 'bunx' && /^(?:vitest|jest)$/.test(args[0]);
  if (esPrueba) {
    const bun = salida.match(/^\s*(\d+) pass\r?\n[ \t]*(\d+) fail\s*$/m);
    const rust = [...salida.matchAll(/^test result\. (?:ok|FAILED)\. (\d+) passed; (\d+) failed;/gm)];
    const pasaron = bun ? Number(bun[1]) : rust.reduce((total, r) => total + Number(r[1]), 0);
    const fallaron = bun ? Number(bun[2]) : rust.reduce((total, r) => total + Number(r[2]), 0);
    resumen = bun || rust.length ? `Corrió las pruebas (${pasaron} pasaron, ${fallaron} fallaron)` : 'Corrió las pruebas';
  } else if (programa === 'rg' || programa === 'grep') {
    resumen = resumenBusqueda(args, salida, programa === 'rg');
  } else if (programa === 'cat' && args.length === 1 && !args[0].startsWith('-')) {
    resumen = resumenArchivo('Leyó', args[0]);
  } else if (programa === 'sed' && args.length === 3 && args[0] === '-n' && /^\d+(?:,\d+)?p$/.test(args[1]) && !args[2].startsWith('-')) {
    resumen = resumenArchivo('Leyó', args[2]);
  }
  const fallo = codigo != null && codigo !== 0 ? ` · código de salida ${codigo}` : '';
  return `${resumen}${fallo}`;
}

export function recortarDetalle(texto?: string) {
  if (!texto) return undefined;
  const limiteCaracteres = 2000;
  const lineas = texto.slice(0, limiteCaracteres).split('\n', 41);
  if (lineas.length <= 40 && texto.length <= limiteCaracteres) return texto;
  const recorte = lineas.slice(0, 40).join('\n').slice(0, limiteCaracteres - 1);
  return `${recorte}…`;
}
