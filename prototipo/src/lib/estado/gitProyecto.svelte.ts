// Última lectura del tablero: la barra no lanza procesos ni sondeos adicionales.
export const gitProyecto = $state<Record<string, { rama: string; cambios: number; adelante: number; atras: number } | null>>({});
