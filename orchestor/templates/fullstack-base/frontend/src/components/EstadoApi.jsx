import React from 'react';
import { useFetch } from '../hooks/useFetch.js';
import { getHealth } from '../services/api.js';

export function EstadoApi() {
  const { data, loading, error } = useFetch(getHealth);

  if (loading) {
    return (
      <div className="cargando">
        <span className="spinner spinner-sm" aria-hidden="true" />
        <span>Comprobando estado del servidor...</span>
      </div>
    );
  }

  if (error) {
    return (
      <div className="aviso aviso-error" role="alert">
        <strong>Error de conexión:</strong> {error}
      </div>
    );
  }

  return (
    <div className="aviso aviso-exito">
      <strong>Servidor conectado:</strong> {data?.ok ? 'API operativa' : 'Respuesta desconocida'}
    </div>
  );
}

export default EstadoApi;
