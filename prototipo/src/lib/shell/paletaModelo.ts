import type { NombreIcono } from '$lib/iconos';

/** Secciones visibles de la paleta, en el orden en que se muestran. */
export const ordenSecciones = ['Esta fase', 'Ir a', 'Acciones', 'Ver', 'Tareas', 'Proyectos', 'Agentes', 'Conversaciones', 'Skills', 'Más'] as const;
export type SeccionPaleta = typeof ordenSecciones[number];

const iconosComando: Record<string, NombreIcono> = {
  ajustes: 'ajustes', llaves: 'candado', 'nuevo-proyecto': 'mas', 'agregar-proyecto': 'descargar',
  'nueva-conversacion': 'chat', 'agentes-detectar': 'girando', 'agentes-agregar': 'agente',
  fuentes: 'panel', 'panel-inspector': 'panel', 'lista-proyectos': 'ordenar', lienzo: 'mosaico',
  atras: 'atras', cuotas: 'reloj', trabajos: 'celular', hoy: 'sol', 'bot-quimera': 'chat', coordinar: 'nodo',
  proyectos: 'maletin', agentes: 'agente', skills: 'herramienta', automatizaciones: 'reloj', siguiente: 'campana',
  'fase-aprobar': 'check', 'fase-auditar': 'escudo', 'fase-ajustar': 'ajustar', 'fase-descartar': 'cerrar',
  consumo: 'onda', terminal: 'codigo', navegador: 'globo', notas: 'notas', inspector: 'ojo', apps: 'ventanas',
  concentracion: 'pausa', recorrido: 'play',
};

export function iconoComando(id: string): NombreIcono {
  return iconosComando[id] ?? 'panel';
}

/** Sección de un comando del registro de escritorio según su menú. */
export function seccionMenu(menu: string): SeccionPaleta {
  if (menu === 'Fase') return 'Esta fase';
  if (menu === 'Ir' || menu === 'Ventana') return 'Ir a';
  if (menu === 'Ver') return 'Ver';
  return 'Acciones';
}

/** Ordena por sección sin alterar el orden relativo dentro de cada una. */
export function agruparPorSeccion<T extends { seccion: SeccionPaleta }>(opciones: T[]): T[] {
  const posicion = (s: SeccionPaleta) => ordenSecciones.indexOf(s);
  return opciones.map((o, i) => ({ o, i })).sort((x, y) => posicion(x.o.seccion) - posicion(y.o.seccion) || x.i - y.i).map(({ o }) => o);
}

/** Convierte un atajo del registro («CmdOrCtrl+Alt+D») o uno ya escrito («⌘⇧A») en teclas separadas. */
export function teclasAtajo(atajo: string | undefined, mac: boolean): string[] {
  if (!atajo) return [];
  if (!atajo.includes('+')) return [...atajo];
  const nombres: Record<string, string> = mac
    ? { CmdOrCtrl: '⌘', Cmd: '⌘', Ctrl: '⌃', Alt: '⌥', Shift: '⇧', Super: '⌘', Enter: '↩' }
    : { CmdOrCtrl: 'Ctrl', Cmd: 'Ctrl', Ctrl: 'Ctrl', Alt: 'Alt', Shift: 'Mayús', Super: 'Win', Enter: '↩' };
  return atajo.split('+').filter(Boolean).map(tecla => nombres[tecla] ?? tecla.toUpperCase());
}

export type GrupoPaleta = SeccionPaleta | 'Te necesita' | 'Recientes' | 'Mejor resultado';

export type EntradaPaleta = {
  id: string;
  titulo: string;
  detalle?: string;
  alias?: readonly string[];
  destino?: string;
  tecla?: string;
  seccion: SeccionPaleta;
};

export type ResultadosPaleta<T> = { titulo: GrupoPaleta; filas: T[] }[];

const comandosConDestino: Readonly<Record<string, string>> = {
  ajustes: 'ajustes', llaves: 'llaves', 'lista-proyectos': 'lista-proyectos', lienzo: 'lienzo',
  cuotas: 'cuotas', trabajos: 'trabajos', hoy: 'hoy', 'bot-quimera': 'bot-quimera',
  coordinar: 'coordinar', proyectos: 'lista-proyectos', agentes: 'agentes', skills: 'skills',
  automatizaciones: 'automatizaciones', consumo: 'consumo', terminal: 'terminal', navegador: 'navegador',
  notas: 'notas', inspector: 'inspector', apps: 'apps', concentracion: 'concentracion',
};

export function destinoComando(id: string): string | undefined {
  return comandosConDestino[id];
}

/** La primera entrada aporta nombre y acción. Las demás aportan los términos de búsqueda y el atajo. */
export function destinosUnicos<T extends EntradaPaleta>(entradas: readonly T[]): T[] {
  const destinos = new Map<string, T>();
  for (const entrada of entradas) {
    const clave = entrada.destino ?? entrada.id;
    const previa = destinos.get(clave);
    if (!previa) {
      destinos.set(clave, entrada);
      continue;
    }
    destinos.set(clave, {
      ...previa,
      detalle: previa.detalle ?? (entrada.detalle === previa.titulo ? undefined : entrada.detalle),
      tecla: previa.tecla ?? entrada.tecla,
      alias: [...new Set([...previa.alias ?? [], entrada.titulo, ...entrada.alias ?? [],
        ...(entrada.detalle ? [entrada.detalle] : [])])],
    });
  }
  return [...destinos.values()];
}

const normalizar = (texto: string) => texto.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLocaleLowerCase('es-CR');

function coincidencia(texto: string, consulta: string) {
  const normal = normalizar(texto);
  if (normal.startsWith(consulta)) return 0;
  for (const palabra of normal.matchAll(/[\p{L}\p{N}]+/gu)) {
    if (normal.startsWith(consulta, palabra.index)) return 1;
  }
  return normal.includes(consulta) ? 2 : Infinity;
}

export function buscarPaleta<T extends EntradaPaleta>(entradas: readonly T[], consulta: string, catalogo: readonly T[] = []): ResultadosPaleta<T> {
  const q = normalizar(consulta.trim());
  if (!q) return [];
  const ordenar = (fila: T, remoto = false) => {
    const nombre = coincidencia(fila.titulo, q);
    const texto = [fila.detalle ?? '', ...fila.alias ?? [], `${fila.titulo} ${fila.detalle ?? ''} ${fila.alias?.join(' ') ?? ''}`];
    const otros = Math.min(...texto.map(valor => coincidencia(valor, q)));
    // El catálogo puede encontrar una descripción que no viene en la fila.
    return { fila, grado: Math.min(nombre, otros, remoto ? 3 : Infinity), nombre };
  };
  const ordenadas = [...entradas.map(fila => ordenar(fila)), ...catalogo.map(fila => ordenar(fila, true))]
    .filter(r => Number.isFinite(r.grado))
    .sort((a, b) => a.grado - b.grado || (a.nombre < b.nombre ? -1 : a.nombre > b.nombre ? 1 : 0));
  const [mejor, ...resto] = destinosUnicos(ordenadas.map(r => r.fila));
  if (!mejor) return [];
  const porTipo = new Map<SeccionPaleta, T[]>();
  for (const fila of resto) {
    const grupo = porTipo.get(fila.seccion);
    if (grupo) grupo.push(fila);
    else porTipo.set(fila.seccion, [fila]);
  }
  return [{ titulo: 'Mejor resultado', filas: [mejor] },
    ...Array.from(porTipo, ([titulo, filas]) => ({ titulo, filas }))];
}

export function sugerenciasPaleta<T extends EntradaPaleta>(
  atencion: readonly T[], recientes: readonly T[], acciones: readonly T[], secciones: readonly T[],
): ResultadosPaleta<T> {
  const grupos: readonly [GrupoPaleta, readonly T[], number][] = [
    ['Te necesita', atencion, 2], ['Recientes', recientes, 3], ['Acciones', acciones, 2], ['Ir a', secciones, 7],
  ];
  const vistos = new Set<string>();
  return grupos.flatMap(([titulo, opciones, limite]) => {
    const filas: T[] = [];
    for (const fila of opciones) {
      const clave = fila.destino ?? fila.id;
      if (vistos.has(clave)) continue;
      vistos.add(clave);
      filas.push(fila);
      if (filas.length === limite) break;
    }
    return filas.length ? [{ titulo, filas }] : [];
  });
}
