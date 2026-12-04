import type { EstadoIntegracion, Proveedor } from './tipos';

export type Invocar = (comando: string, argumentos?: Record<string, unknown>) => Promise<unknown>;
const invokeNative: Invocar = async (comando, argumentos) => {
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke(comando, argumentos);
};

export function mensajeSeguro(error: unknown, proveedor = 'la integración') {
  const texto = error instanceof Error ? error.message : String(error ?? '');
  if (texto.length > 240 || /bearer\s+\S+|access[_-]?token|refresh[_-]?token|client[_-]?secret|token=[^&\s]{8,}/i.test(texto)) {
    return `No se pudo completar la solicitud a ${proveedor}. Revisa la conexión y vuelve a intentarlo.`;
  }
  return texto || `No se pudo completar la solicitud a ${proveedor}.`;
}

export function crearIntegraciones(invocar: Invocar) {
  const llamar = <T>(comando: string, argumentos?: Record<string, unknown>) => invocar(comando, argumentos) as Promise<T>;
  return {
    estado: () => llamar<EstadoIntegracion[]>('integraciones_estado'),
    desconectar: (proveedor: Proveedor) => llamar<void>('integraciones_desconectar', { proveedor }),
    oauth: (proveedor: 'gmail' | 'spotify') => llamar<void>('integraciones_oauth_conectar', { proveedor }),
    oauthConfigurarClientId: (proveedor: 'spotify', clientId: string) => llamar<void>('integraciones_oauth_configurar_client_id', { proveedor, clientId }),
    trelloConectar: (apiKey: string, token: string) => llamar<void>('trello_conectar', { apiKey, token }),
    tableros: () => llamar<unknown[]>('trello_tableros'),
    listas: (tablero: string) => llamar<unknown[]>('trello_listas', { tablero }),
    tarjetas: (lista: string) => llamar<unknown[]>('trello_tarjetas', { lista }),
    crearTarjeta: (lista: string, nombre: string, descripcion: string, confirmado: boolean) => llamar<unknown>('trello_crear_tarjeta', { lista, nombre, descripcion, confirmado }),
    moverTarjeta: (tarjeta: string, lista: string, confirmado: boolean) => llamar<unknown>('trello_mover_tarjeta', { tarjeta, lista, confirmado }),
    editarTarjeta: (tarjeta: string, nombre: string, descripcion: string, confirmado: boolean) => llamar<unknown>('trello_editar_tarjeta', { tarjeta, nombre, descripcion, confirmado }),
    gmailListar: () => llamar<unknown[]>('gmail_listar'),
    gmailLeer: (id: string) => llamar<unknown>('gmail_leer', { id }),
    gmailEnviar: (para: string, asunto: string, texto: string, confirmado: boolean) => llamar<void>('gmail_enviar', { para, asunto, texto, confirmado }),
    spotifyActual: () => llamar<unknown>('spotify_actual'),
    spotifyControl: (accion: string, confirmado: boolean) => llamar<void>('spotify_control', { accion, confirmado }),
    spotifyBuscar: (consulta: string) => llamar<unknown>('spotify_buscar', { consulta }),
  };
}

export const integraciones = crearIntegraciones(invokeNative);
