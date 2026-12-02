export const barra = $state({ panelesSolicitados: 0 });

export function solicitarPaneles() { barra.panelesSolicitados++; }
