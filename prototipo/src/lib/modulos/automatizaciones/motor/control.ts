import type { Paso } from './modelo';

export function contieneTextoInvisible(texto: string): boolean { return /[\u200b-\u200f\u202a-\u202e\u2060-\u2069\ufeff]/.test(texto); }

export function contarPasos(pasos: Paso[]): number {
  return pasos.reduce((n, p) => n + 1 + (p.tipo === 'condicion' ? contarPasos(p.si ?? []) + contarPasos(p.no ?? []) : p.tipo === 'repetir' ? contarPasos(p.pasos ?? []) : 0), 0);
}

export function normalizarPasos(pasos: Paso[]): Paso[] {
  return pasos.map((p, i) => {
    const copia = structuredClone(p);
    if (!['agente', 'condicion', 'repetir', 'archivo'].includes(p.tipo)) return copia;
    copia.id ||= `paso_${i + 1}`;
    if (copia.tipo === 'condicion') {
      copia.si = normalizarPasos(copia.si ?? []);
      copia.no = normalizarPasos(copia.no ?? []);
    } else if (copia.tipo === 'repetir') copia.pasos = normalizarPasos(copia.pasos ?? []);
    return copia;
  });
}

function validarReferencias(texto: string, anteriores: Set<string>, repetir: boolean): string | null {
  let resto = texto;
  while (resto.includes('{{')) {
    resto = resto.slice(resto.indexOf('{{'));
    const fin = resto.indexOf('}}');
    if (fin < 0) return 'Falta cerrar una referencia con }}.';
    const ruta = resto.slice(2, fin).trim();
    if (!/^(fecha|indice|elemento(\.[^.{}]+)*|pasos\.[^.{}]+\.salida(\.[^.{}]+)*|disparador\.[^.{}]+(\.[^.{}]+)*)$/.test(ruta)) return `La referencia «${ruta}» no es válida.`;
    if (ruta.startsWith('pasos.') && !anteriores.has(ruta.split('.')[1])) return `La referencia «${ruta}» debe apuntar a un paso anterior.`;
    if (!repetir && /^(elemento(\.|$)|indice$)/.test(ruta)) return `La referencia «${ruta}» solo se puede usar dentro de repetir.`;
    resto = resto.slice(fin + 2);
  }
  return null;
}

export function cambia(paso: Paso): boolean {
  if (paso.tipo === 'archivo') return true;
  if (paso.tipo === 'condicion') return (Array.isArray(paso.si) && paso.si.some(cambia)) || (Array.isArray(paso.no) && paso.no.some(cambia));
  return paso.tipo === 'repetir' && Array.isArray(paso.pasos) && paso.pasos.some(cambia);
}

export function validarPasos(pasos: Paso[]): string | null {
  if (!pasos.length) return 'La automatización debe tener entre 1 y 20 pasos.';
  const vistos = new Set<string>();
  function lista(pasos: Paso[], previos: Set<string>, nivel: number, repetir: boolean): string | null {
    const anteriores = new Set(previos);
    for (const [i, paso] of pasos.entries()) {
      if (nivel > 2) return 'Se permiten hasta dos niveles de anidación.';
      const id = paso.id || `paso_${i+1}`;
      if (!/^[a-zA-Z0-9_-]{1,100}$/.test(id)) return 'El identificador debe tener entre 1 y 100 caracteres y usar solo letras ASCII, números, guion o guion bajo.';
      if (vistos.has(id)) return `El paso «${id}» está repetido.`;
      vistos.add(id);
      if (vistos.size > 20) return 'Se permiten hasta 20 pasos en total.';
      if (!['agente', 'condicion', 'repetir', 'archivo'].includes(paso.tipo)) {
        anteriores.add(id);
        continue;
      }
      if (paso.si_falla !== undefined && !['seguir','detener'].includes(paso.si_falla)) return 'El paso tiene datos inválidos.';
      const reintentos = paso.reintentos ?? 0, espera = paso.espera_segundos ?? 5;
      if (cambia(paso) && reintentos !== 0) return "Los pasos que hacen cambios no admiten reintentos.";
      if (!Number.isInteger(reintentos) || reintentos < 0 || reintentos > 3 || !Number.isInteger(espera) || espera < 5 || espera > 600) return 'Revisá los reintentos y la espera (5 a 600 segundos).';
      if ([...(paso.tipo === "archivo" ? paso.titulo : paso.nombre) ?? ""].length > 120) return 'El nombre del paso admite hasta 120 caracteres.';
      const refs = (texto: string) => validarReferencias(texto, anteriores, repetir);
      let error: string | null;
      switch (paso.tipo) {
        case 'archivo': {
          if (!paso.carpeta?.startsWith('/') || paso.carpeta.includes('{{')) return 'Elegí una carpeta fija existente.';
          if (typeof paso.nombre !== 'string' || typeof paso.contenido !== 'string' || (paso.reemplazar !== undefined && typeof paso.reemplazar !== 'boolean')) return 'El paso tiene datos inválidos.';
          if ((error = refs(paso.nombre) || refs(paso.contenido))) return error;
          const literal = paso.nombre.replace(/\{\{[^{}]+\}\}/g, 'dato');
          if (contieneTextoInvisible(paso.nombre) || !literal || literal.startsWith('.') || literal.includes('..') || /[ .]$/.test(literal) || /[\/\\:<>|?*"\u0000-\u001f\u007f-\u009f]/.test(literal) || new TextEncoder().encode(literal).length > 255 || /^(CON|PRN|AUX|NUL|CONIN\$|CONOUT\$|COM[0-9]|LPT[0-9])\s*(\.|$)/i.test(literal)) return 'El nombre del archivo no es válido.';
          break;
        }
        case 'agente':
          if (paso.agente !== 'codex') return 'El único agente disponible para automatizaciones es Codex.';
          if (paso.cuenta && !/^[a-zA-Z0-9_-]{1,100}$/.test(paso.cuenta)) return 'El identificador debe tener entre 1 y 100 caracteres y usar solo letras ASCII, números, guion o guion bajo.';
          if (!paso.instruccion?.trim() || [...paso.instruccion].length > 8000) return 'La instrucción debe tener entre 1 y 8000 caracteres.';
          if (!paso.carpeta?.startsWith('/')) return 'La carpeta debe ser una ruta absoluta a un directorio existente.';
          if ((error = refs(paso.instruccion))) return error;
          break;
        case 'condicion':
          if (!Array.isArray(paso.reglas) || !Array.isArray(paso.si) || !Array.isArray(paso.no) || (paso.union !== undefined && !['todas','alguna'].includes(paso.union))) return 'El paso tiene datos inválidos.';
          if (!paso.reglas.length) return 'Agregá una regla a la condición.';
          for (const regla of paso.reglas) {
            if (typeof regla.valor !== 'string' || (regla.comparar !== undefined && typeof regla.comparar !== 'string') ||
              !['igual','distinto','contiene','no_contiene','vacio','no_vacio','mayor','menor'].includes(regla.operador)) return 'El paso tiene datos inválidos.';
            if ((error = refs(regla.valor))) return error;
            if (!['vacio', 'no_vacio'].includes(regla.operador) && (error = refs(regla.comparar ?? ''))) return error;
          }
          if ((error = lista(paso.si ?? [], anteriores, nivel+1, repetir) || lista(paso.no ?? [], anteriores, nivel+1, repetir))) return error;
          break;
        case 'repetir': {
          if (typeof paso.lista !== 'string' || !Array.isArray(paso.pasos)) return 'El paso tiene datos inválidos.';
          const tope = paso.tope ?? 20;
          if (!Number.isInteger(tope) || tope < 1 || tope > 100) return 'El tope debe ser de 1 a 100.';
          if ((error = refs(paso.lista ?? ''))) return error;
          if (!/^\s*\{\{[^{}]+\}\}\s*$/.test(paso.lista ?? '')) return 'Elegí una referencia a una lista.';
          if ((error = lista(paso.pasos ?? [], anteriores, nivel+1, true))) return error;
          break;
        }
      }
      anteriores.add(id);
    }
    return null;
  }
  return lista(pasos, new Set(), 0, false);
}
