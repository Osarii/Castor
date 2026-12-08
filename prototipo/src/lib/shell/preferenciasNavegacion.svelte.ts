import { abrirAcordeonDeVista, acordeonesIniciales, alternarFijado, cambiarAcordeon, CLAVE_NAVEGACION, leerPreferencias, grupoDe, opcionesGuardables, esVistaReanudable,
  type DestinoNavegacion, type GrupoEspacio, type VistaNavegacion } from './navegacionModelo';

const almacen = typeof window === 'undefined' ? undefined : {
  getItem: (clave: string) => window.localStorage.getItem(clave),
  setItem: (clave: string, valor: string) => window.localStorage.setItem(clave, valor),
};
export const preferenciasNavegacion = $state(leerPreferencias(almacen));

function guardar() {
  try { almacen?.setItem(CLAVE_NAVEGACION, JSON.stringify(preferenciasNavegacion)); }
  catch { /* La selección queda disponible durante la sesión. */ }
}

export function recordarVista(id: VistaNavegacion, anterior: DestinoNavegacion) {
  const grupo = grupoDe(id);
  const guardados = preferenciasNavegacion.acordeones;
  const abiertos = abrirAcordeonDeVista(guardados, id, anterior);
  const cambioPestana = opcionesGuardables(grupo).some(pestana => pestana.id === id) && preferenciasNavegacion.pestanas[grupo.id] !== id;
  if (abiertos !== guardados) preferenciasNavegacion.acordeones = abiertos;
  if (cambioPestana) preferenciasNavegacion.pestanas[grupo.id] = id;
  const cambioVista = esVistaReanudable(id) && preferenciasNavegacion.ultimaVista !== id;
  if (cambioVista) preferenciasNavegacion.ultimaVista = id;
  if (abiertos !== guardados || cambioPestana || cambioVista) guardar();
}

export function guardarAcordeon(grupo: GrupoEspacio, abrir: boolean, destino: DestinoNavegacion) {
  const abiertos = acordeonesIniciales(preferenciasNavegacion.acordeones, destino);
  preferenciasNavegacion.acordeones = cambiarAcordeon(abiertos, grupo, abrir);
  guardar();
}

export function fijarProyecto(id: string) {
  preferenciasNavegacion.fijados = alternarFijado(preferenciasNavegacion.fijados, id);
  guardar();
}
