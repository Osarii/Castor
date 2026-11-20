export class ApiError extends Error {
  constructor(message, status = 0) {
    super(message);
    this.status = status;
  }
}
export async function api(path, method = "GET", data) {
  let response;
  try {
    response = await fetch("/api/" + path, {
      method,
      headers: data ? { "Content-Type": "application/json" } : {},
      ...(data ? { body: JSON.stringify(data) } : {}),
      signal: AbortSignal.timeout(20000),
    });
  } catch (error) {
    throw new ApiError(
      error.name === "TimeoutError"
        ? "El servicio tardó demasiado. Revisa la conexión e inténtalo de nuevo."
        : "No pudimos conectar con Castor. Revisa tu conexión e inténtalo de nuevo.",
    );
  }
  let value;
  try {
    value = await response.json();
  } catch {
    throw new ApiError(
      "El servicio devolvió una respuesta inesperada. Inténtalo de nuevo.",
      response.status,
    );
  }
  if (!response.ok)
    throw new ApiError(
      value.error || "No se pudo completar la operación.",
      response.status,
    );
  return value;
}
export function parseReceipt(text) {
  if (new TextEncoder().encode(text).length > 4096)
    throw new Error("El comprobante es demasiado grande.");
  let data;
  try {
    data = JSON.parse(text);
  } catch {
    throw new Error("El comprobante no es un archivo JSON válido.");
  }
  if (
    !/^[a-f0-9-]{36}$/.test(data?.id) ||
    !/^[a-f0-9]{64}$/.test(data?.tracking_token)
  )
    throw new Error(
      "El comprobante no contiene una referencia y una clave válidas.",
    );
  return { id: data.id, token: data.tracking_token };
}
export function download(name, data, mime = "application/json") {
  const blob = new Blob(
    [typeof data === "string" ? data : JSON.stringify(data, null, 2)],
    { type: mime },
  );
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
export const statuses = {
  nuevo: "Nuevo",
  en_revision: "En revisión",
  planificado: "Planificado",
  resuelto: "Resuelto",
  cerrado: "Cerrado",
};
export const kinds = {
  bug: "Un error",
  recomendacion: "Una idea",
  experiencia: "Mi experiencia",
};
export const roles = {
  admin: "Administrador",
  agent: "Gestión",
  viewer: "Solo consulta",
};
export const actions = {
  login: "Inicio de sesión",
  create_report: "Reporte recibido",
  triage_report: "Seguimiento actualizado",
  create_user: "Cuenta creada",
  update_user: "Cuenta actualizada",
  rotate_tracking: "Clave de seguimiento reemplazada",
  prepare_mission: "Propuesta de misión guardada",
};
