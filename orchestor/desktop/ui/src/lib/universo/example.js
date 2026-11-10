import { adaptarRun, adaptarUniverso } from './adapter.js';
// Escenarios ilustrativos FS3/FS4; no son evidencia ni transcripciones de runs reales.
const res = (id, veredicto) => ({ id, proyecto_id: 'weir', proyecto_nombre: 'Weir', objetivo: id === 'FS3' ? 'Verificación independiente del candidato' : 'Reparación de pruebas en sandbox', supervisor: 'claude', implementadores: ['codex', 'antigravity'], auditor: 'claude', veredicto });
const resumenes = [res('FS3', 'VERIFIED'), res('FS4', 'FAILED')];
export const adaptadorEjemplo = {
  async universo() {
    const u = adaptarUniverso([{ id: 'weir', nombre: 'Weir' }, { id: 'castor', nombre: 'Castor' }, { id: 'sandbox', nombre: 'Laboratorio' }], resumenes);
    if (new URLSearchParams(location.search).get('stress') === '200') {
      u.galaxias = Array.from({ length: 200 }, (_, i) => ({ ...u.galaxias[0], id: `ejemplo-${i}`, nombre: `Proyecto ${String(i + 1).padStart(3,'0')}`, runs: u.galaxias[0].runs.map(r => ({ ...r, proyectoId: `ejemplo-${i}` })) }));
    }
    return { ...u, ejemplo: true };
  },
  async run(id) {
    const resumen = resumenes.find(r => r.id === id);
    if (!resumen) throw new Error('Run de ejemplo inexistente');
    const nombres = ['Contrato S0 validado', 'Plan del orquestador', 'Implementación aislada', 'Pruebas deterministas', 'Auditoría independiente'];
    const run = adaptarRun(resumen, {
      eventos: nombres.map((nombre,i) => ({ id: i + 1, fase: nombre, tipo: id === 'FS4' && i === 3 ? 'provider_failed' : 'provider_completed', agente: ['claude','claude','codex',null,'claude'][i], rol: i === 4 ? 'auditor' : 'supervisor', en: `2026-11-10T12:00:0${i}Z`, resumen: nombre })),
      recibos: ['codex','antigravity','claude'].map(agente => ({ agente, rol: agente === 'claude' ? 'auditor' : 'implementador', fase: 'Ejemplo', exit_code: id === 'FS4' && agente === 'codex' ? 1 : 0, tokens: { total_tokens: 2400 }, cola_salida: 'Salida de ejemplo. No se ha ejecutado ningún agente.' })),
      ciclos: [{ candidato: { archivos: [{ path: 'src/ejemplo.rs', agent: 'codex' }] } }],
    });
    return { ...run, ejemplo: true, agentes: run.agentes.map(a => ({ ...a, lunas: a.rol === 'Implementador' ? [{ id: 'skill-ejemplo', nombre: 'Revisión de código', tipo: 'skill', ejemplo: true }] : [] })) };
  },
};
