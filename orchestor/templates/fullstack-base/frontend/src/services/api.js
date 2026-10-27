// Cliente HTTP de la app. Toda llamada a /api pasa por aquí.

// Error de la API con el estado HTTP y, si el backend los envía, los errores por campo.
export class ErrorApi extends Error {
  constructor(mensaje, status, campos) {
    super(mensaje);
    this.name = 'ErrorApi';
    this.status = status;
    this.campos = campos || null;
  }
}

// Token de sesión: lo pone ProveedorSesion (components/app/Sesion.jsx) y viaja en cada petición.
let tokenSesion = null;
let alExpirar = null;
export function configurarSesion({ token, onExpirar } = {}) {
  tokenSesion = token || null;
  if (onExpirar !== undefined) alExpirar = onExpirar;
}

export async function peticion(metodo, ruta, cuerpo) {
  const headers = {};
  if (cuerpo !== undefined) headers['Content-Type'] = 'application/json';
  if (tokenSesion) headers.Authorization = `Bearer ${tokenSesion}`;
  let res;
  try {
    res = await fetch(ruta, {
      method: metodo,
      headers: Object.keys(headers).length ? headers : undefined,
      body: cuerpo !== undefined ? JSON.stringify(cuerpo) : undefined,
    });
  } catch {
    throw new ErrorApi('No se pudo conectar con el servidor', 0);
  }
  if (res.status === 401 && tokenSesion && alExpirar && !ruta.endsWith('/login')) alExpirar();
  if (res.status === 204) return null;
  let datos = null;
  try {
    datos = await res.json();
  } catch {
    // Respuesta sin JSON
  }
  if (!res.ok) {
    throw new ErrorApi(datos?.error || `Error HTTP ${res.status}`, res.status, datos?.campos);
  }
  return datos;
}

export const api = {
  get: (ruta) => peticion('GET', ruta),
  post: (ruta, cuerpo) => peticion('POST', ruta, cuerpo),
  put: (ruta, cuerpo) => peticion('PUT', ruta, cuerpo),
  del: (ruta) => peticion('DELETE', ruta),
};

function consulta(parametros = {}) {
  const pares = Object.entries(parametros).filter(([, v]) => v !== undefined && v !== null && v !== '');
  return pares.length ? `?${new URLSearchParams(pares).toString()}` : '';
}

// Cliente de un recurso creado en el backend con crearRecurso (lib/recurso.js).
export function recursoApi(base) {
  return {
    listar: (parametros) => api.get(`${base}${consulta(parametros)}`),
    todos: (parametros) => api.get(`${base}${consulta({ ...parametros, todos: 1 })}`).then((r) => r.datos),
    obtener: (id) => api.get(`${base}/${id}`),
    crear: (datos) => api.post(base, datos),
    actualizar: (id, datos) => api.put(`${base}/${id}`, datos),
    eliminar: (id) => api.del(`${base}/${id}`),
    urlCsv: (parametros) => `${base}/exportar.csv${consulta(parametros)}`,
  };
}

// Autenticación (backend: rutasAuth en lib/auth.js).
export const authApi = {
  login: (correo, clave) => api.post('/api/auth/login', { correo, clave }),
  logout: () => api.post('/api/auth/logout'),
  yo: () => api.get('/api/auth/yo').then((r) => r.usuario),
};

// Flujo de estados (backend: rutasFlujo en lib/estados.js).
export function flujoApi(base) {
  return {
    cambiarEstado: (id, estado, nota) => api.post(`${base}/${id}/estado`, { estado, nota }),
    historial: (id) => api.get(`${base}/${id}/historial`),
    flujo: () => api.get(`${base}/flujo`),
  };
}

export async function getHealth() {
  return api.get('/api/health');
}
