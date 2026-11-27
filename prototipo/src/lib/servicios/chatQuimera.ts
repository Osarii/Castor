// Servicio del chat de orquestación de Quimera.
// Conecta con el comando Tauri `chat_quimera` (implementado en Rust).

import { invoke } from '@tauri-apps/api/core';
import type { NuevoObjetivoInput } from './objetivos';

export type IntencionChatQuimera =
  | 'construir'
  | 'estado'
  | 'informe'
  | 'pausar'
  | 'continuar'
  | 'cancelar'
  | 'ayuda';

export interface ContextoChatQuimera {
  proyecto_id: string;
  repo: string;
  base_commit: string;
  archivos_codigo?: string[];
  archivos_pruebas?: string[];
  carpeta_docs?: string;
  test_command?: string;
  objetivo_id?: string;
}

export interface RespuestaChatQuimera {
  intencion: IntencionChatQuimera;
  respuesta: string;
  plan: NuevoObjetivoInput | null;
  objetivo_id: string | null;
}

export type InvocadorTauri = <T>(comando: string, args?: Record<string, unknown>) => Promise<T>;

export type ValidacionContexto =
  | { ok: true; contexto: ContextoChatQuimera }
  | { ok: false; faltantes: string[]; errores: string[]; mensaje: string };

export const RAICES_PERMITIDAS_FIBER = ['src/', 'tests/', 'workflows/', 'docs/'] as const;

const INTENCIONES_VALIDAS: ReadonlySet<string> = new Set<IntencionChatQuimera>([
  'construir',
  'estado',
  'informe',
  'pausar',
  'continuar',
  'cancelar',
  'ayuda',
]);

const FRASES_CONTROL = new Set([
  'estado', 'estado actual', 'estado del objetivo', 'informe', 'informe del objetivo',
  'reporte', 'pausa', 'pausar', 'sigue', 'continuar', 'continua', 'reanudar',
  'cancela', 'cancelar', 'ayuda',
]);

/**
 * Indica si un mensaje corresponde a una orden de control (no requiere listas de archivos de alcance).
 */
export function esMensajeControl(mensaje: string): boolean {
  const normalizado = mensaje.trim().toLowerCase().normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/[^\p{L}\p{N}]+/gu, ' ')
    .trim().replace(/\s+/g, ' ');
  return FRASES_CONTROL.has(normalizado);
}

/**
 * Convierte un texto multilínea en una lista limpia y sin duplicados de rutas relativas.
 */
export function parsearListaRutas(texto: string): string[] {
  const vistas = new Set<string>();
  const resultado: string[] = [];
  for (const linea of texto.split(/\r?\n/)) {
    const limpia = linea.trim();
    if (!limpia || vistas.has(limpia)) continue;
    vistas.add(limpia);
    resultado.push(limpia);
  }
  return resultado;
}

/**
 * Valida una ruta exacta relativa permitida por Fiber (`src/`, `tests/`, `workflows/` o `docs/`).
 */
export function validarRutaArchivoFiber(ruta: string): string | null {
  const limpia = ruta.trim();
  if (!limpia) return 'La ruta no puede estar vacía.';
  if (limpia.startsWith('/') || /^[a-zA-Z]:[\\/]/.test(limpia) || limpia.startsWith('~')) {
    return `La ruta «${limpia}» debe ser relativa al repositorio, no absoluta.`;
  }
  if (limpia.includes('\\')) {
    return `La ruta «${limpia}» debe usar barras «/» en lugar de «\\».`;
  }
  if (limpia.split('/').some((seg) => seg === '..' || seg === '.')) {
    return `La ruta «${limpia}» no puede contener «..» ni «.».`;
  }
  if (/[*?[\]]/.test(limpia)) {
    return `La ruta «${limpia}» debe ser exacta, sin patrones ni comodines (*, ?).`;
  }
  if (limpia.endsWith('/')) {
    return `La ruta «${limpia}» debe apuntar a un archivo concreto, no a una carpeta.`;
  }
  const raizValida = RAICES_PERMITIDAS_FIBER.some((r) => limpia.startsWith(r) && limpia.length > r.length);
  if (!raizValida) {
    return `La ruta «${limpia}» debe empezar por src/, tests/, workflows/ o docs/.`;
  }
  return null;
}

/**
 * Valida `carpeta_docs` (opcional; si se indica, debe vivir dentro de `docs/`).
 */
export function validarCarpetaDocs(carpeta: string | undefined): string | null {
  const limpia = (carpeta ?? '').trim();
  if (!limpia) return null;
  if (limpia.startsWith('/') || /^[a-zA-Z]:[\\/]/.test(limpia) || limpia.startsWith('~')) {
    return `La carpeta de documentos «${limpia}» debe ser relativa al repositorio.`;
  }
  if (limpia.includes('\\')) {
    return `La carpeta de documentos «${limpia}» debe usar barras «/».`;
  }
  if (limpia.split('/').some((seg) => seg === '..' || seg === '.')) {
    return `La carpeta de documentos «${limpia}» no puede contener «..» ni «.».`;
  }
  if (/[*?[\]]/.test(limpia)) {
    return `La carpeta de documentos «${limpia}» no puede incluir comodines.`;
  }
  const sinBarraFinal = limpia.replace(/\/+$/, '');
  if (sinBarraFinal !== 'docs' && !sinBarraFinal.startsWith('docs/')) {
    return `La carpeta de documentos «${limpia}» debe estar dentro de docs/.`;
  }
  return null;
}

/**
 * Valida las listas `archivos_codigo`, `archivos_pruebas` y `carpeta_docs`.
 */
export function validarRutasAlcance(opciones: {
  archivos_codigo?: string[];
  archivos_pruebas?: string[];
  carpeta_docs?: string;
  exigirListas?: boolean;
}): { ok: boolean; errores: string[] } {
  const errores: string[] = [];
  const codigo = (opciones.archivos_codigo ?? []).map((r) => r.trim()).filter(Boolean);
  const pruebas = (opciones.archivos_pruebas ?? []).map((r) => r.trim()).filter(Boolean);

  if (opciones.exigirListas) {
    if (codigo.length === 0) {
      errores.push('Indica al menos un archivo en «Archivos de código» para construir.');
    }
    if (pruebas.length === 0) {
      errores.push('Indica al menos un archivo en «Archivos de pruebas» para construir.');
    }
  }

  for (const r of codigo) {
    const err = validarRutaArchivoFiber(r);
    if (err) errores.push(err);
  }
  for (const r of pruebas) {
    const err = validarRutaArchivoFiber(r);
    if (err) errores.push(err);
  }

  const setCodigo = new Set(codigo);
  const repetidas = pruebas.filter((r) => setCodigo.has(r));
  if (repetidas.length > 0) {
    errores.push(
      `No puedes incluir la misma ruta en código y en pruebas: ${repetidas.join(', ')}.`,
    );
  }

  const errDocs = validarCarpetaDocs(opciones.carpeta_docs);
  if (errDocs) errores.push(errDocs);

  return { ok: errores.length === 0, errores };
}

/**
 * Verifica que el contexto mínimo del proyecto/trabajo esté completo antes de invocar `chat_quimera`.
 * Si `exigirAlcance` es true (intención construir), exige `base_commit`, `archivos_codigo` y `archivos_pruebas` válidos.
 */
export function validarContextoChat(
  contexto: Partial<ContextoChatQuimera> | null | undefined,
  exigirAlcance = false,
): ValidacionContexto {
  const faltantes: string[] = [];
  const errores: string[] = [];
  const proyectoId = contexto?.proyecto_id?.trim() ?? '';
  const repo = contexto?.repo?.trim() ?? '';
  const baseCommit = contexto?.base_commit?.trim() ?? '';

  if (!proyectoId) faltantes.push('trabajo vinculado (proyecto_id)');
  if (!repo) faltantes.push('repositorio (repo)');
  if (exigirAlcance && !baseCommit) faltantes.push('commit base (base_commit)');

  if (faltantes.length > 0) {
    errores.push(`Falta configurar: ${faltantes.join(', ')}.`);
  }

  const codigo = (contexto?.archivos_codigo ?? []).map((r) => r.trim()).filter(Boolean);
  const pruebas = (contexto?.archivos_pruebas ?? []).map((r) => r.trim()).filter(Boolean);
  const carpetaDocs = contexto?.carpeta_docs?.trim().replace(/\/+$/, '') || '';

  const valRutas = validarRutasAlcance({
    archivos_codigo: codigo,
    archivos_pruebas: pruebas,
    carpeta_docs: carpetaDocs || undefined,
    exigirListas: exigirAlcance,
  });
  if (!valRutas.ok) {
    errores.push(...valRutas.errores);
  }

  if (errores.length > 0) {
    return {
      ok: false,
      faltantes,
      errores,
      mensaje: errores.join(' '),
    };
  }

  const limpio: ContextoChatQuimera = {
    proyecto_id: proyectoId,
    repo,
    base_commit: baseCommit,
  };
  if (codigo.length > 0) limpio.archivos_codigo = codigo;
  if (pruebas.length > 0) limpio.archivos_pruebas = pruebas;
  if (carpetaDocs) limpio.carpeta_docs = carpetaDocs;
  const testCommand = contexto?.test_command?.trim();
  if (testCommand) limpio.test_command = testCommand;
  const objetivoId = contexto?.objetivo_id?.trim();
  if (objetivoId) limpio.objetivo_id = objetivoId;

  return { ok: true, contexto: limpio };
}

/**
 * Indica si una intención modifica o detiene trabajo en curso y requiere confirmación explícita.
 */
export function requiereConfirmacionAccion(intencion: IntencionChatQuimera): intencion is 'cancelar' | 'continuar' {
  return intencion === 'cancelar' || intencion === 'continuar';
}

/**
 * Indica si la respuesta trae un plan de construcción editable listo para revisión.
 */
export function esRespuestaConPlan(res: RespuestaChatQuimera): res is RespuestaChatQuimera & { plan: NuevoObjetivoInput } {
  return res.intencion === 'construir' && res.plan !== null;
}

/**
 * Crea una instancia del servicio de chat con un invocador inyectable (útil para pruebas con doble).
 */
export function crearServicioChatQuimera(invocar: InvocadorTauri = invoke) {
  return {
    async enviar(
      mensaje: string,
      contexto: Partial<ContextoChatQuimera>,
    ): Promise<RespuestaChatQuimera> {
      const texto = mensaje.trim();
      if (!texto) {
        throw new Error('Escribe un mensaje antes de enviar.');
      }

      const exigirAlcance = !esMensajeControl(texto);
      const validacion = validarContextoChat(contexto, exigirAlcance);
      if (!validacion.ok) {
        throw new Error(validacion.mensaje);
      }

      const respuesta = await invocar<RespuestaChatQuimera>('chat_quimera', {
        mensaje: texto,
        contexto: validacion.contexto,
      });

      if (!respuesta || typeof respuesta !== 'object' || !INTENCIONES_VALIDAS.has(respuesta.intencion)) {
        throw new Error('Respuesta inválida del chat de Quimera.');
      }

      return {
        intencion: respuesta.intencion,
        respuesta: typeof respuesta.respuesta === 'string' ? respuesta.respuesta : '',
        plan: respuesta.plan ?? null,
        objetivo_id: respuesta.objetivo_id ?? null,
      };
    },
  };
}

export const servicioChatQuimera = crearServicioChatQuimera();
