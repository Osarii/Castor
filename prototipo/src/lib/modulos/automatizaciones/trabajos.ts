import type { servicioObjetivos, NuevoObjetivoInput, ObjetivoPersistente } from '$lib/servicios/objetivos';

/** Copia solo el contrato de entrada: el motor crea fases, intentos y presupuesto nuevos. */
export function prepararTrabajo(origen: ObjetivoPersistente, solicitud: string): NuevoObjetivoInput {
  if (origen.cancelado) throw new Error('El objetivo de referencia está cancelado. Elige otro antes de repetirlo.');
  return structuredClone({
    solicitud_id: solicitud, titulo: origen.titulo,
    cuenta_codex: origen.cuenta_codex ?? undefined,
    cuenta_claude: origen.cuenta_claude ?? undefined,
    cuenta_agy: origen.cuenta_agy ?? undefined,
    politica: { ...origen.politica, vence_en: undefined },
    tareas: origen.tareas.map(t => {
      if (!t.variantes?.length) throw new Error(`La fase «${t.criterio}» no tiene un contrato reutilizable.`);
      return {
        id: t.id, criterio: t.criterio, depende_de: t.depende_de,
        variantes: t.variantes, revision_manual: t.revision_manual,
        archivos_aceptacion: t.archivos_aceptacion,
        prueba_aceptacion: t.prueba_aceptacion ?? undefined,
        cuenta: t.cuenta ?? undefined,
      };
    }),
  });
}

export async function ejecutarTrabajo(origenId: string, solicitud: string,
  motor: Pick<typeof servicioObjetivos, 'listar' | 'crear' | 'aprobarTarea' | 'continuar'>,
  prepararVinculo: (origenId: string) => (nueva: ObjetivoPersistente) => Promise<void>) {
  const origen = (await motor.listar()).find(o => o.id === origenId);
  if (!origen) throw new Error('El objetivo de referencia ya no existe.');
  const vincular = prepararVinculo(origenId);
  const nueva = await motor.crear(prepararTrabajo(origen, solicitud));
  await vincular(nueva);
  const primera = nueva.tareas.find(t => t.depende_de.length === 0);
  // El clic autoriza el inicio; las revisiones manuales posteriores siguen en Fases.
  const resultado = primera?.revision_manual
    ? await motor.aprobarTarea(nueva.id, primera.id, 'boton:automatizaciones')
    : await motor.continuar(nueva.id, true);
  return `Ejecución ${nueva.id} aceptada por el motor. Estado: ${resultado.estado}. Consulta sus fases e historial para ver el resultado del trabajo.`;
}
