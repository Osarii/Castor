export type Estado = 'activo' | 'verificado' | 'fallido' | 'bloqueado' | 'cancelado' | 'reparando' | 'pendiente';
export interface Luna { id: string; nombre: string; tipo: 'skill' | 'plugin' | 'mod'; ejemplo?: boolean }
export interface Agente { id: string; nombre: string; rol: string; modelo: string | null; esfuerzo: string | null; tokens: number | null; estado: Estado; actividad: string; archivos: string[]; lunas: Luna[]; salida: string }
export interface Fase { id: string; numero: number; nombre: string; agente: string | null; rol: string | null; estado: Estado; en: string | null; detalle: string }
export interface Run { id: string; proyectoId: string; nombre: string; estado: Estado; agentes: Agente[]; fases: Fase[]; candidato: string | null; ejemplo: boolean }
export interface Galaxia { id: string; nombre: string; runs: Run[]; activa: boolean }
export interface Universo { galaxias: Galaxia[]; ejemplo: boolean }
export interface Navegacion { galaxia: string | null; run: string | null; agente: string | null }
