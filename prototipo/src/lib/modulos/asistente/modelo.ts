export const paneles = ['tablero', 'navegador', 'ajustes', 'reuniones', 'reportes', 'biblioteca', 'trabajos', 'concentracion', 'actividad', 'consumo', 'notas'] as const;
export const vistas = ['hoy', 'proyectos', 'entradas', 'biblioteca', 'ajustes'] as const;
export type Proveedor = 'codex' | 'claude';
export type Estado = 'reposo' | 'escuchando' | 'pensando' | 'respondiendo';
export type Accion =
  | { tipo: 'vista'; vista: typeof vistas[number] }
  | { tipo: 'panel'; panel: typeof paneles[number] }
  | { tipo: 'mostrar' | 'minimizar' | 'cerrar'; ventana: number }
  | { tipo: 'organizar' | 'resumir' }
  | { tipo: 'proyecto'; proyecto: number }
  | { tipo: 'tarea'; tarea: number }
  | { tipo: 'buscar'; texto: string }
  | { tipo: 'tema'; tema: 'claro' | 'oscuro' }
  | { tipo: 'borrador'; proyecto: number; titulo: string; criterio: string };
export type Respuesta = { texto: string; acciones: Accion[] };
export type Contexto = { proyectos: string[]; tareas: { nombre: string; estado: string }[]; ventanas: string[] };
const cadena = (x: unknown, max: number): x is string => typeof x === 'string' && new TextEncoder().encode(x).length <= max && !/[\u0000-\u0008\u000b-\u001f\u007f]/u.test(x);
const indice = (x: unknown, n: number) => typeof x === 'number' && Number.isInteger(x) && x >= 0 && x < n;
const contiene = (lista: readonly string[], x: unknown) => typeof x === 'string' && lista.includes(x);
export function validarRespuesta(valor: unknown, c: Contexto): Respuesta {
  const falla = () => { throw new Error('La respuesta contiene acciones inválidas. Vuelve a intentarlo.'); };
  if (!valor || typeof valor !== 'object' || Array.isArray(valor)) return falla();
  const r = valor as Record<string, unknown>;
  if (Object.keys(r).sort().join(',') !== 'acciones,texto' || !cadena(r.texto, 6000) || !Array.isArray(r.acciones) || r.acciones.length > 8) return falla();
  for (const valor of r.acciones) {
    if (!valor || typeof valor !== 'object' || Array.isArray(valor)) return falla();
    const a = valor as Record<string, unknown>;
    let campos: string[], ok: boolean;
    switch (a.tipo) {
      case 'vista': campos = ['tipo', 'vista']; ok = contiene(vistas, a.vista); break;
      case 'panel': campos = ['tipo', 'panel']; ok = contiene(paneles, a.panel); break;
      case 'mostrar': case 'minimizar': case 'cerrar': campos = ['tipo', 'ventana']; ok = indice(a.ventana, c.ventanas.length); break;
      case 'proyecto': campos = ['tipo', 'proyecto']; ok = indice(a.proyecto, c.proyectos.length); break;
      case 'tarea': campos = ['tipo', 'tarea']; ok = indice(a.tarea, c.tareas.length); break;
      case 'buscar': campos = ['tipo', 'texto']; ok = cadena(a.texto, 300) && !!a.texto.trim(); break;
      case 'tema': campos = ['tipo', 'tema']; ok = contiene(['claro', 'oscuro'], a.tema); break;
      case 'borrador': campos = ['tipo', 'proyecto', 'titulo', 'criterio']; ok = indice(a.proyecto, c.proyectos.length) && cadena(a.titulo, 200) && !!a.titulo.trim() && cadena(a.criterio, 3000); break;
      case 'organizar': case 'resumir': campos = ['tipo']; ok = true; break;
      default: return falla();
    }
    if (!ok || Object.keys(a).sort().join(',') !== campos.sort().join(',')) return falla();
  }
  return valor as Respuesta;
}
export function elegirProveedor(disponibles: readonly Proveedor[], guardado: string | null): Proveedor | '' {
  return disponibles.find(p => p === guardado) ?? disponibles[0] ?? '';
}
export function proveedoresValidos(valor: unknown): Proveedor[] {
  return Array.isArray(valor) ? [...new Set(valor.filter((p): p is Proveedor => p === 'codex' || p === 'claude'))] : [];
}
export function estadoAsistente(ocupado: boolean, respuesta: boolean, escuchando = false): Estado {
  return escuchando ? 'escuchando' : ocupado ? 'pensando' : respuesta ? 'respondiendo' : 'reposo';
}
export function resumirContexto(c: Contexto): string {
  const estados = new Map<string, number>();
  for (const t of c.tareas) estados.set(t.estado, (estados.get(t.estado) ?? 0) + 1);
  return `${c.proyectos.length} proyectos, ${c.tareas.length} tareas y ${c.ventanas.length} ventanas en esta consulta.${estados.size ? ` Tareas por estado: ${[...estados].map(([estado, n]) => `${estado}: ${n}`).join(', ')}.` : ''}`;
}
export function describir(a: Accion, c: Contexto): string {
  switch (a.tipo) {
    case 'vista': return `Ir a ${a.vista}`;
    case 'panel': return `Abrir panel: ${a.panel}`;
    case 'mostrar': case 'minimizar': case 'cerrar': return `${a.tipo === 'mostrar' ? 'Mostrar' : a.tipo === 'cerrar' ? 'Cerrar (se descartan borradores sin guardar)' : 'Minimizar'}: ${c.ventanas[a.ventana]}`;
    case 'organizar': return 'Organizar ventanas';
    case 'proyecto': return `Abrir proyecto: ${c.proyectos[a.proyecto]}`;
    case 'tarea': return `Abrir tarea: ${c.tareas[a.tarea].nombre}`;
    case 'buscar': return `Buscar en proyectos y tareas: ${a.texto}`;
    case 'tema': return `Usar tema ${a.tema}`;
    case 'borrador': return `Preparar borrador editable: ${a.titulo}`;
    case 'resumir': return 'Consultar el resumen de estado de esta respuesta';
  }
}
