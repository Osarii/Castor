import { aplicarRolesAManifiesto, auditorIndependiente, validarConfigRolesMision, type Agente, type ConfigRolesMision } from '$lib/util/rolesAgentes';
import type { ModoPermisos } from '$lib/modulos/permisos/modelo';
import type { ModoObjetivo, NuevoObjetivoInput } from './contrato';
import { validarHorarioFormulario } from './horarioPresentacion';

interface ContextoManifiesto { proyectoId: string; repoPath: string; baseCommit: string; comandoPruebas: string }
interface DatosCrearObjetivo {
  habilitarVentana: boolean;
  horaInicio: string;
  horaFin: string;
  diasVentana: number[];
  venceEn: string;
  modoAvanzadoJson: boolean;
  planJson: string;
  roles: ConfigRolesMision;
  manifiestoJson: string;
  agentePrimario: Agente;
  incluirReemplazo: boolean;
  manifiestoReemplazoJson: string;
  agenteReemplazo: Agente;
  dependenciasTexto: string;
  archivosAceptacionTexto: string;
  tareaId: string;
  criterio: string;
  revisionManual: boolean;
  cuentaFase: string;
  permisos: ModoPermisos;
  solicitudId: string;
  titulo: string;
  cuentaCodex: string;
  cuentaClaude: string;
  cuentaAgy: string;
  modo: ModoObjetivo;
  intentosAgente: number;
  intentosTotales: number;
  estancamiento: number;
  maxInvocaciones: number | undefined;
  maxFasesPorCorrida: number | undefined;
  concurrenciaFases: number;
  repartirCuentas: boolean;
}

export function generarManifiestoPorDefecto(contexto: ContextoManifiesto, agente: Agente, cfgRoles?: ConfigRolesMision) {
    const { proyectoId, repoPath, baseCommit, comandoPruebas } = contexto;
    const base: Record<string, unknown> = {
      schema: 'orchestor.mission/v1',
      name: 'Misión persistente Quimera',
      project: {
        id: proyectoId,
        repo: repoPath,
        base_commit: baseCommit,
        test_command: comandoPruebas,
      },
      objective: 'Implementar funcionalidad persistente verificable',
      plantilla: null,
      authorized_files: ['**'],
      assignments: [
        {
          id: 'principal',
          agent: agente,
          write_scope: ['**'],
        },
      ],
      budget: {
        max_provider_invocations: 12,
        max_repairs: 0,
      },
    };
    const finalObj = cfgRoles
      ? aplicarRolesAManifiesto(base, {
          ...cfgRoles,
          implementador: { ...cfgRoles.implementador, agente },
          auditor: { ...cfgRoles.auditor, agente: auditorIndependiente(agente, cfgRoles.auditor.agente) },
        })
      : base;
    return JSON.stringify(finalObj, null, 2);
  }

export function construirSolicitud(datos: DatosCrearObjetivo): NuevoObjetivoInput {
    const { habilitarVentana, horaInicio, horaFin, diasVentana, venceEn, modoAvanzadoJson, planJson, roles, manifiestoJson, agentePrimario, incluirReemplazo, manifiestoReemplazoJson, agenteReemplazo, dependenciasTexto, archivosAceptacionTexto, tareaId, criterio, revisionManual, cuentaFase, permisos, solicitudId, titulo, cuentaCodex, cuentaClaude, cuentaAgy, modo, intentosAgente, intentosTotales, estancamiento, maxInvocaciones, maxFasesPorCorrida, concurrenciaFases, repartirCuentas } = datos;
    const { ventanas_utc, vence_en } = validarHorarioFormulario(habilitarVentana, horaInicio, horaFin, diasVentana, venceEn);
    let tareas = [];

    if (modoAvanzadoJson && planJson.trim()) {
      try {
        tareas = JSON.parse(planJson);
      } catch {
        throw new Error('El JSON del plan de tareas contiene errores de sintaxis');
      }
    } else {
      const valRoles = validarConfigRolesMision(roles);
      if (!valRoles.ok) throw new Error(valRoles.error);

      let manObj;
      try {
        manObj = JSON.parse(manifiestoJson);
      } catch {
        throw new Error('El manifiesto del agente primario no es un JSON válido');
      }

      const p = manObj?.project ?? {};
      if (!p.id || !p.repo || !p.base_commit) throw new Error('Falta el proyecto, el repositorio o el commit base en el manifiesto. Complétalos en la configuración del proyecto.');
      if (!manObj?.authorized_files?.length) throw new Error('Indica en el manifiesto qué archivos puede modificar el agente.');
      const manPrimario = aplicarRolesAManifiesto(manObj, roles);
      if (manPrimario.objective === 'Implementar funcionalidad persistente verificable') manPrimario.objective = criterio.trim() || titulo.trim();
      const variantes = [{ agente: agentePrimario, manifiesto: manPrimario }];

      if (incluirReemplazo) {
        let manReemplazo;
        try {
          manReemplazo = JSON.parse(manifiestoReemplazoJson);
        } catch {
          throw new Error('El manifiesto del implementador de reemplazo no es un JSON válido');
        }
        const rolesReemplazo: ConfigRolesMision = {
          supervisor: roles.supervisor,
          implementador: { ...roles.implementador, agente: agenteReemplazo, modelo: '' },
          auditor: { ...roles.auditor, agente: auditorIndependiente(agenteReemplazo, roles.auditor.agente) },
        };
        if (manReemplazo.objective === 'Implementar funcionalidad persistente verificable') manReemplazo.objective = criterio.trim() || titulo.trim();
        variantes.push({
          agente: agenteReemplazo,
          manifiesto: aplicarRolesAManifiesto(manReemplazo, rolesReemplazo),
        });
      }

      const deps = dependenciasTexto
        .split(',')
        .map((s) => s.trim())
        .filter(Boolean);

      const archs = archivosAceptacionTexto
        .split('\n')
        .map((s) => s.trim())
        .filter(Boolean);

      tareas = [
        {
          id: tareaId.trim() || 'principal',
          criterio: criterio.trim(),
          depende_de: deps,
          variantes,
          revision_manual: revisionManual,
          archivos_aceptacion: archs,
          ...(cuentaFase ? { cuenta: cuentaFase } : {}),
        },
      ];
    }

    return {
      permisos_confirmados: permisos === 'completo',
      solicitud_id: solicitudId,
      titulo: titulo.trim(),
      ...(cuentaCodex ? { cuenta_codex: cuentaCodex } : {}),
      ...(cuentaClaude ? { cuenta_claude: cuentaClaude } : {}),
      ...(cuentaAgy ? { cuenta_agy: cuentaAgy } : {}),
      politica: {
        permisos,
        modo,
        intentos_por_agente: Number(intentosAgente),
        intentos_totales: Number(intentosTotales),
        sustituciones: Math.max(0, ...tareas.map((t: any) => (t.variantes?.length ?? 1) - 1)),
        estancamiento: Number(estancamiento),
        ...(ventanas_utc.length > 0 ? { ventanas_utc } : {}),
        ...(vence_en ? { vence_en } : {}),
        ...(maxInvocaciones ? { max_invocaciones: Number(maxInvocaciones) } : {}),
        ...(maxFasesPorCorrida !== undefined && maxFasesPorCorrida !== null ? { max_fases_por_corrida: Number(maxFasesPorCorrida) } : {}),
        concurrencia_maxima_fases: Number(concurrenciaFases),
        repartir_cuentas: repartirCuentas,
      },
      tareas,
    };
  }

