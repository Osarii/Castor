// Fuente de datos en memoria con la misma forma que recursoApi (services/api.js):
// listar con búsqueda, filtros, orden y paginación; crear, actualizar y eliminar.
// Sirve para las páginas de patrones y para pruebas de componentes sin backend.
import { ErrorApi } from '../services/api.js';

export function crearFuenteMemoria(inicial = [], { buscarEn = [], validar, demora = 0 } = {}) {
  let filas = inicial.map((f) => ({ ...f }));
  let siguienteId = filas.reduce((max, f) => Math.max(max, f.id || 0), 0) + 1;
  const esperar = () => new Promise((r) => setTimeout(r, demora));

  return {
    async listar({ q = '', pagina = 1, porPagina = 10, orden, dir = 'asc', ...filtros } = {}) {
      await esperar();
      const texto = String(q).trim().toLowerCase();
      let lista = filas.filter((f) => !texto || buscarEn.some((c) => String(f[c] ?? '').toLowerCase().includes(texto)));
      for (const [campo, valor] of Object.entries(filtros)) {
        if (valor !== '' && valor !== undefined) lista = lista.filter((f) => String(f[campo]) === String(valor));
      }
      if (orden) {
        lista = [...lista].sort((a, b) => {
          const r = typeof a[orden] === 'number' ? a[orden] - b[orden] : String(a[orden]).localeCompare(String(b[orden]), 'es');
          return dir === 'desc' ? -r : r;
        });
      }
      const paginas = Math.max(1, Math.ceil(lista.length / porPagina));
      const actual = Math.min(Math.max(1, Number(pagina)), paginas);
      return { datos: lista.slice((actual - 1) * porPagina, actual * porPagina), total: lista.length, pagina: actual, porPagina, paginas };
    },
    async todos() {
      await esperar();
      return filas.map((f) => ({ ...f }));
    },
    async crear(datos) {
      await esperar();
      const campos = validar?.(datos);
      if (campos && Object.values(campos).some(Boolean)) throw new ErrorApi('Revisa los datos del formulario', 400, campos);
      const nuevo = { ...datos, id: siguienteId++ };
      filas = [nuevo, ...filas];
      return nuevo;
    },
    async actualizar(id, datos) {
      await esperar();
      const campos = validar?.({ ...filas.find((f) => f.id === id), ...datos });
      if (campos && Object.values(campos).some(Boolean)) throw new ErrorApi('Revisa los datos del formulario', 400, campos);
      filas = filas.map((f) => (f.id === id ? { ...f, ...datos } : f));
      return filas.find((f) => f.id === id);
    },
    async eliminar(id) {
      await esperar();
      filas = filas.filter((f) => f.id !== id);
      return null;
    },
  };
}
