import type { NombreIcono } from '$lib/iconos';

export const categoriasAjustes = [
  { id: 'cuenta', titulo: 'Cuenta y correo', icono: 'usuario', busqueda: 'GitHub sesión confirmar reenviar' },
  { id: 'accesibilidad', titulo: 'Accesibilidad', icono: 'ajustes', busqueda: 'Tamaño texto daltónico colores reducir movimiento destellos' },
  { id: 'agentes', titulo: 'Agentes y ejecución', icono: 'nodo', busqueda: 'Permisos tareas concurrencia fases simultáneas cuentas Codex Claude Gravity' },
  { id: 'api_keys', titulo: 'API keys', icono: 'ajustes', busqueda: 'API llavero modelos Anthropic OpenAI DeepSeek Google OpenRouter' },
  { id: 'voz', titulo: 'Voz', icono: 'mic', busqueda: 'Dictado local micrófono transcripción español modelo rápido preciso' },
  { id: 'avisos', titulo: 'Avisos del sistema', icono: 'campana', busqueda: 'Notificaciones permisos' },
  { id: 'consumo', titulo: 'Consumo de IA', icono: 'onda', busqueda: 'tokens llamadas costos precios cuotas modelos' },
  { id: 'integraciones', titulo: 'Integraciones', icono: 'nodo', busqueda: 'conectar proveedores servicios' },
  { id: 'estilo', titulo: 'Estilo visual adicional', icono: 'sol', busqueda: 'apariencia sombras controles vista previa notificación' },
] as const satisfies readonly { id: string; titulo: string; icono: NombreIcono; busqueda: string }[];

export type CategoriaAjustes = typeof categoriasAjustes[number]['id'];

export function buscarAjustes(consulta: string) {
  const normalizar = (valor: string) => valor.normalize('NFD').replace(/\p{M}/gu, '').toLocaleLowerCase('es-CR');
  const terminos = normalizar(consulta).trim().split(/\s+/).filter(Boolean);
  return categoriasAjustes.filter(categoria => {
    const indice = normalizar(`${categoria.titulo} ${categoria.busqueda}`);
    return terminos.every(termino => indice.includes(termino));
  });
}
