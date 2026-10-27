import { useCallback, useEffect, useRef, useState } from 'react';
import { useAvisos } from '../components/app/Interaccion.jsx';

// Estado completo de un listado remoto: búsqueda (con espera de 300 ms), filtros, orden, paginación
// y acciones crear / actualizar / eliminar con avisos y recarga automática.
// fuente: el cliente de recursoApi('/api/...') (o crearFuenteMemoria en patrones y pruebas).
// nombre: 'Producto' para los mensajes («Producto creado»).
export function useRecurso(fuente, { nombre = 'Registro', porPagina = 10, ordenInicial = '', filtrosIniciales = {} } = {}) {
  const avisos = useAvisos();
  const [busqueda, setBusqueda] = useState('');
  const [busquedaAplicada, setBusquedaAplicada] = useState('');
  const [filtros, setFiltros] = useState(filtrosIniciales);
  const [orden, setOrden] = useState({ campo: ordenInicial, dir: 'asc' });
  const [pagina, setPagina] = useState(1);
  const [estado, setEstado] = useState({ datos: [], total: 0, paginas: 1, cargando: true, error: null });
  const [version, setVersion] = useState(0);
  const fuenteRef = useRef(fuente);
  fuenteRef.current = fuente;

  useEffect(() => {
    const espera = setTimeout(() => { setBusquedaAplicada(busqueda); setPagina(1); }, 300);
    return () => clearTimeout(espera);
  }, [busqueda]);

  const parametros = { q: busquedaAplicada, pagina, porPagina, orden: orden.campo, dir: orden.dir, ...filtros };
  const clave = JSON.stringify(parametros);

  useEffect(() => {
    let vigente = true;
    setEstado((e) => ({ ...e, cargando: true, error: null }));
    fuenteRef.current.listar(JSON.parse(clave))
      .then((r) => { if (vigente) setEstado({ datos: r.datos, total: r.total, paginas: r.paginas, cargando: false, error: null }); })
      .catch((err) => { if (vigente) setEstado((e) => ({ ...e, cargando: false, error: err.message || 'No se pudieron cargar los datos' })); });
    return () => { vigente = false; };
  }, [clave, version]);

  const recargar = useCallback(() => setVersion((v) => v + 1), []);

  const ordenarPor = useCallback((campo) => {
    setOrden((o) => ({ campo, dir: o.campo === campo && o.dir === 'asc' ? 'desc' : 'asc' }));
    setPagina(1);
  }, []);

  const filtrar = useCallback((campo, valor) => {
    setFiltros((f) => ({ ...f, [campo]: valor }));
    setPagina(1);
  }, []);

  // Las acciones relanzan el error para que el formulario pueda mostrar los errores por campo.
  const crear = useCallback(async (datos) => {
    try {
      const creado = await fuenteRef.current.crear(datos);
      avisos.exito(`${nombre} creado`);
      recargar();
      return creado;
    } catch (err) {
      if (!err.campos) avisos.error(err.message);
      throw err;
    }
  }, [avisos, nombre, recargar]);

  const actualizar = useCallback(async (id, datos) => {
    try {
      const actualizado = await fuenteRef.current.actualizar(id, datos);
      avisos.exito('Cambios guardados');
      recargar();
      return actualizado;
    } catch (err) {
      if (!err.campos) avisos.error(err.message);
      throw err;
    }
  }, [avisos, recargar]);

  const eliminar = useCallback(async (id) => {
    try {
      await fuenteRef.current.eliminar(id);
      avisos.exito(`${nombre} eliminado`);
      recargar();
      return true;
    } catch (err) {
      avisos.error(err.message);
      return false;
    }
  }, [avisos, nombre, recargar]);

  return {
    ...estado,
    pagina,
    setPagina,
    busqueda,
    setBusqueda,
    filtros,
    filtrar,
    orden,
    ordenarPor,
    recargar,
    crear,
    actualizar,
    eliminar,
    urlCsv: fuente.urlCsv ? fuente.urlCsv({ q: busquedaAplicada, orden: orden.campo, dir: orden.dir, ...filtros }) : null,
  };
}

export default useRecurso;
