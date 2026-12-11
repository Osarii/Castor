const colores: Record<string, string> = {
  verificada: '--ok', integrada: '--ok', verificado: '--ok', verificadas: '--ok', integradas: '--ok', hecha: '--ok', terminado: '--ok', ok: '--ok',
  en_curso: '--traza-en-curso', enCurso: '--traza-en-curso', trabajando: '--traza-en-curso', running: '--traza-en-curso', curso: '--traza-en-curso',
  pendiente: '--txt2', pendientes: '--txt2', queued: '--txt2',
  detenida: '--atn', interrumpida: '--atn', requiere_atencion: '--atn', esperando_aprobacion: '--atn',
  bloqueada: '--atn', bloqueado: '--atn', esperando_operador: '--atn', auditoria_incompleta: '--atn', parcial: '--atn', necesita: '--atn', espera: '--atn',
  fallida: '--rojo', fallidas: '--rojo', fallida_auditoria: '--rojo', error: '--rojo',
  descartada: '--txt3', descartadas: '--txt3', dormida: '--txt3', cached: '--txt3',
};

export function colorEstado(estado: string) {
  const clave = estado.replace(/([a-z])([A-Z])/g, '$1_$2').normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().replace(/[\s-]+/g, '_');
  return `var(${colores[clave] ?? '--txt2'})`;
}
