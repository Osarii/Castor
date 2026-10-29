/**
 * Validador de formato SPEC.md compartido entre la plantilla y el catálogo.
 * Especificación formal: catalog/SPEC-FORMATO.md
 */

export const SECCIONES_VALIDAS = [
  'Qué hace',
  'Endpoints',
  'Tablas',
  'Páginas',
  'Roles',
  'Dependencias',
  'Puntos de ajuste',
  'Pruebas',
];

export function normalizarRutaFicha(entrada) {
  if (typeof entrada !== 'string') return { metodos: '', ruta: '' };
  const str = entrada.trim();
  const mCrud = str.match(/^(\/api\/\S+)\s*\((CRUD.*?)\)/);
  if (mCrud) {
    const metodos = 'CRUD';
    const ruta = mCrud[1];
    return {
      metodos,
      ruta,
      toString() {
        return `${metodos} ${ruta}`;
      },
    };
  }
  const mMethods = str.match(/^([A-Z|]+)\s+(\/api\/\S+)/);
  if (mMethods) {
    const metodos = mMethods[1];
    const ruta = mMethods[2];
    return {
      metodos,
      ruta,
      toString() {
        return `${metodos} ${ruta}`;
      },
    };
  }
  return {
    metodos: '',
    ruta: str,
    toString() {
      return str;
    },
  };
}

export function validarSpec(texto, { area } = {}) {
  const errores = [];

  if (typeof texto !== 'string') {
    return {
      ok: false,
      errores: [{ codigo: 'TAMANO', linea: 1, detalle: 'El contenido debe ser una cadena' }],
      secciones: null,
    };
  }

  const bytes = Buffer.byteLength(texto, 'utf8');
  if (bytes > 4096) {
    errores.push({
      codigo: 'TAMANO',
      linea: 1,
      detalle: `El archivo supera los 4096 bytes (${bytes} bytes)`,
    });
  }

  const lineas = texto.split(/\r?\n/);
  if (lineas.length > 120) {
    errores.push({
      codigo: 'TAMANO',
      linea: 121,
      detalle: `El archivo supera las 120 líneas (${lineas.length} líneas)`,
    });
  }

  // 1. Verificaciones por línea (control, delimitador, formato prohibido)
  for (let i = 0; i < lineas.length; i++) {
    const l = lineas[i];
    const numLinea = i + 1;

    if (/[\x00-\x08\x0B\x0C\x0E-\x1F\x7F]/.test(l)) {
      errores.push({
        codigo: 'CONTROL',
        linea: numLinea,
        detalle: 'Contiene caracteres de control no permitidos',
      });
    }

    if (l.includes('CASTOR_')) {
      errores.push({
        codigo: 'DELIMITADOR',
        linea: numLinea,
        detalle: 'No se permite el texto "CASTOR_" reservado para delimitadores del motor',
      });
    }

    if (l.includes('```') || /<[a-zA-Z/][^>]*>/.test(l)) {
      errores.push({
        codigo: 'LINEA',
        linea: numLinea,
        detalle: 'No se permiten bloques de código ni etiquetas HTML',
      });
    }
  }

  // 2. Encabezado
  const primerLinea = lineas[0] || '';
  const matchEncabezado = primerLinea.match(/^#\s+([a-z][a-z0-9-]{1,40}|app)$/);
  if (!matchEncabezado) {
    errores.push({
      codigo: 'ENCABEZADO',
      linea: 1,
      detalle: 'La primera línea debe ser "# <área>" (# app o # <id>)',
    });
  } else if (area && matchEncabezado[1] !== area) {
    errores.push({
      codigo: 'ENCABEZADO',
      linea: 1,
      detalle: `El área "${matchEncabezado[1]}" no coincide con la esperada "${area}"`,
    });
  }

  // 3. Estructura de secciones
  const seccionesDetectadas = [];
  const lineasPorSeccion = new Map();
  const lineasHeader = new Map();
  let seccionActual = null;

  for (let i = 1; i < lineas.length; i++) {
    const numLinea = i + 1;
    const l = lineas[i];

    if (l.startsWith('## ')) {
      const nombre = l.slice(3).trim();
      seccionesDetectadas.push({ nombre, linea: numLinea });
      lineasHeader.set(nombre, numLinea);
      seccionActual = nombre;
      if (!lineasPorSeccion.has(nombre)) {
        lineasPorSeccion.set(nombre, []);
      }
    } else if (seccionActual) {
      lineasPorSeccion.get(seccionActual).push({ texto: l, linea: numLinea });
    } else if (l.trim().length > 0) {
      errores.push({ codigo: 'LINEA', linea: numLinea, detalle: 'Contenido fuera de sección' });
    }
  }

  for (const { nombre, linea } of seccionesDetectadas) {
    if (!SECCIONES_VALIDAS.includes(nombre)) {
      errores.push({
        codigo: 'SECCION_DESCONOCIDA',
        linea,
        detalle: `Sección desconocida: "## ${nombre}"`,
      });
    }
  }

  const nombresDetectados = seccionesDetectadas
    .map((s) => s.nombre)
    .filter((n) => SECCIONES_VALIDAS.includes(n));

  for (const obligatoria of SECCIONES_VALIDAS) {
    if (!nombresDetectados.includes(obligatoria)) {
      errores.push({
        codigo: 'SECCION_FALTA',
        linea: lineas.length || 1,
        detalle: `Falta la sección obligatoria "## ${obligatoria}"`,
      });
    }
  }

  let idxValido = 0;
  for (const { nombre, linea } of seccionesDetectadas) {
    if (!SECCIONES_VALIDAS.includes(nombre)) continue;
    const esperado = SECCIONES_VALIDAS[idxValido];
    if (nombre !== esperado) {
      errores.push({
        codigo: 'SECCION_ORDEN',
        linea,
        detalle: `Sección "## ${nombre}" fuera de orden; se esperaba "## ${esperado || 'fin'}"`,
      });
    } else {
      idxValido++;
    }
  }

  const secciones = {
    que_hace: '',
    endpoints: [],
    tablas: [],
    paginas: [],
    roles: [],
    dependencias: [],
    puntos_de_ajuste: [],
    pruebas: [],
  };

  // 4. Contenido de Qué hace
  if (lineasPorSeccion.has('Qué hace')) {
    const items = lineasPorSeccion.get('Qué hace');
    const noVacias = items.filter((it) => it.texto.trim().length > 0);
    const headerLinea = lineasHeader.get('Qué hace') || 2;
    if (noVacias.length === 0) {
      errores.push({
        codigo: 'SECCION_VACIA',
        linea: headerLinea,
        detalle: 'La sección "Qué hace" no puede estar vacía',
      });
    } else {
      const parrafo = noVacias.map((it) => it.texto.trim()).join(' ');
      if (parrafo.length < 1 || parrafo.length > 500) {
        errores.push({
          codigo: 'LINEA',
          linea: noVacias[0].linea,
          detalle: `El párrafo de "Qué hace" debe tener entre 1 y 500 caracteres (tiene ${parrafo.length})`,
        });
      }
      for (const it of noVacias) {
        if (it.texto.trim().startsWith('- ')) {
          errores.push({
            codigo: 'LINEA',
            linea: it.linea,
            detalle: '"Qué hace" debe ser un párrafo continuo, no una lista',
          });
        }
      }
      secciones.que_hace = parrafo;
    }
  }

  // 5. Contenido de secciones 2-8
  const validarLista = (nombreSeccion, clave, parseFila) => {
    if (!lineasPorSeccion.has(nombreSeccion)) return;
    const items = lineasPorSeccion.get(nombreSeccion);
    const noVacias = items.filter((it) => it.texto.trim().length > 0);
    const headerLinea = lineasHeader.get(nombreSeccion) || lineas.length;

    if (noVacias.length === 0) {
      errores.push({
        codigo: 'SECCION_VACIA',
        linea: headerLinea,
        detalle: `La sección "${nombreSeccion}" está vacía; usa "- ninguno" si no aplica`,
      });
      return;
    }

    if (noVacias.length === 1 && noVacias[0].texto.trim() === '- ninguno') {
      secciones[clave] = [];
      return;
    }

    if (noVacias.length > 30) {
      errores.push({
        codigo: 'LINEA',
        linea: noVacias[30].linea,
        detalle: `La sección "${nombreSeccion}" tiene más de 30 líneas`,
      });
    }

    for (const it of noVacias) {
      const trim = it.texto.trim();
      if (trim === '- ninguno' && noVacias.length > 1) {
        errores.push({
          codigo: 'LINEA',
          linea: it.linea,
          detalle: '"- ninguno" no puede combinarse con otros elementos',
        });
        continue;
      }
      if (!trim.startsWith('- ')) {
        errores.push({
          codigo: 'LINEA',
          linea: it.linea,
          detalle: `Línea en "${nombreSeccion}" debe comenzar con "- "`,
        });
        continue;
      }
      if (trim.length > 200) {
        errores.push({
          codigo: 'LINEA',
          linea: it.linea,
          detalle: `Línea en "${nombreSeccion}" excede 200 caracteres`,
        });
      }
      const contenido = trim.slice(2).trim();
      try {
        const parsed = parseFila ? parseFila(contenido, it.linea) : contenido;
        if (parsed !== null && parsed !== undefined) {
          secciones[clave].push(parsed);
        }
      } catch (err) {
        errores.push({ codigo: 'LINEA', linea: it.linea, detalle: err.message });
      }
    }
  };

  validarLista('Endpoints', 'endpoints', (c) => {
    const partes = c.split(/\s+[—–-]\s+/);
    if (partes.length < 2) throw new Error('Formato de endpoint debe ser "<MÉTODOS> <ruta> — <descripción>"');
    const izq = partes[0].trim();
    const descripcion = partes.slice(1).join(' — ').trim();
    const espacio = izq.indexOf(' ');
    if (espacio === -1) throw new Error('Endpoint debe tener "<MÉTODOS> <ruta>"');
    const metodos = izq.slice(0, espacio).trim();
    const ruta = izq.slice(espacio + 1).trim();
    if (!/^(CRUD|[A-Z|]+)$/.test(metodos)) throw new Error(`Métodos HTTP inválidos: "${metodos}"`);
    if (!ruta.startsWith('/api/')) throw new Error(`Ruta de API debe iniciar con "/api/": "${ruta}"`);
    return { metodos, ruta, descripcion };
  });

  validarLista('Tablas', 'tablas', (c) => {
    const partes = c.split(/\s+[—–-]\s+/);
    if (partes.length < 2) throw new Error('Formato de tabla debe ser "<tabla> — <descripción>"');
    const tabla = partes[0].trim();
    const descripcion = partes.slice(1).join(' — ').trim();
    if (!/^[a-z_][a-z0-9_]*$/.test(tabla)) throw new Error(`Nombre de tabla inválido: "${tabla}"`);
    return { tabla, descripcion };
  });

  validarLista('Páginas', 'paginas', (c) => {
    const partes = c.split(/\s+[—–-]\s+/);
    if (partes.length < 2) throw new Error('Formato de página debe ser "<ruta> — <descripción>"');
    const ruta = partes[0].trim();
    const descripcion = partes.slice(1).join(' — ').trim();
    if (!ruta.startsWith('/')) throw new Error(`Ruta de página debe iniciar con "/": "${ruta}"`);
    return { ruta, descripcion };
  });

  validarLista('Roles', 'roles', (c) => {
    const partes = c.split(/\s+[—–-]\s+/);
    if (partes.length < 2) throw new Error('Formato de rol debe ser "<rol> — <descripción>"');
    const rol = partes[0].trim();
    const descripcion = partes.slice(1).join(' — ').trim();
    return { rol, descripcion };
  });

  validarLista('Dependencias', 'dependencias', (c) => {
    if (!/^[a-z][a-z0-9-]{1,40}$/.test(c)) throw new Error(`Identificador de dependencia inválido: "${c}"`);
    return c;
  });

  validarLista('Puntos de ajuste', 'puntos_de_ajuste', (c) => c);

  validarLista('Pruebas', 'pruebas', (c) => {
    const partes = c.split(/\s+[—–-]\s+/);
    if (partes.length < 2) throw new Error('Formato de prueba debe ser "<ruta> — <descripción>"');
    const ruta = partes[0].trim();
    const descripcion = partes.slice(1).join(' — ').trim();
    return { ruta, descripcion };
  });

  return {
    ok: errores.length === 0,
    errores,
    secciones: errores.length === 0 ? secciones : null,
  };
}
