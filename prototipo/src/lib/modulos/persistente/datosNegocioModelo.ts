import type { DatoFaltante } from '$lib/servicios/vistaFases';

const MAX_RESPUESTA_NEGOCIO = 80;

const etiquetas: Record<string, string> = {
  nombre_negocio: 'Nombre del negocio',
  telefono: 'Teléfono',
  direccion: 'Dirección',
  correo: 'Correo',
  horario: 'Horario',
};

function etiqueta(clave: string): string {
  const texto = clave.replaceAll('_', ' ');
  return Object.hasOwn(etiquetas, clave) ? etiquetas[clave] : texto[0].toUpperCase() + texto.slice(1);
}

function respuestaPara(respuestas: Record<string, string>, clave: string): string {
  return Object.hasOwn(respuestas, clave) ? respuestas[clave].trim() : '';
}

export function errorDatosNegocio(datos: readonly DatoFaltante[], respuestas: Record<string, string>): string {
  for (const dato of datos) {
    const respuesta = respuestaPara(respuestas, dato.clave);
    if (!respuesta && dato.obligatorio) return 'Completa este dato obligatorio. ' + dato.pregunta;
    if ([...respuesta].length > MAX_RESPUESTA_NEGOCIO) {
      return 'Escribe hasta 80 caracteres. ' + dato.pregunta;
    }
  }
  return '';
}

function normalizar(texto: string): string {
  return texto.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
}

export function pedidoConDatosNegocio(
  pedido: string, datos: readonly DatoFaltante[], respuestas: Record<string, string>,
): string {
  if (!datos.length) return pedido;
  const contestados = new Map<string, string>();
  const filas = datos.map(({ clave }) => {
    const valor = respuestaPara(respuestas, clave);
    if (valor) {
      const nombres = [clave.replaceAll('_', ' '), etiqueta(clave)];
      if (clave === 'nombre_negocio') nombres.push('nombre', 'nombre de la marca', 'marca', 'nombre de la empresa', 'empresa', 'nombre del proyecto');
      for (const nombre of nombres) contestados.set(normalizar(nombre), valor);
    }
    return '- ' + etiqueta(clave) + ': ' + (valor || 'por confirmar');
  });
  const corregido = pedido.replace(
    /([\p{L}\p{N}_ ]+?)([*_]*[ \t]*(?:[:=–—-][ \t]*[*_]*)?[ \t]*)[«“"(\[]?[ \t]*\bpor confirmar\b[»”")\]]?/giu,
    (marca, rotulo: string, separador: string) => {
      const limpio = normalizar(rotulo.trim().replaceAll('_', ' '));
      for (const [nombre, valor] of contestados) {
        if (limpio === nombre || limpio.endsWith(' ' + nombre)) {
          return rotulo.trimEnd() + (separador.trim() || ':') + ' ' + valor;
        }
      }
      return marca;
    },
  );
  const bloque = ['## Datos del negocio', ...filas];
  if (respuestas.nombre_negocio?.trim()) {
    bloque.push('Usa este nombre en el logo, el título y el pie, según corresponda.');
  }
  return [...bloque, '', corregido].join('\n').trim();
}
