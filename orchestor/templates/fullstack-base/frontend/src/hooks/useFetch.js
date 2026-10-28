import { useState, useEffect } from 'react';
import { api } from '../services/api.js';

// Hook para peticiones GET.
// - Con un string (ruta), pasa por services/api.js y lleva la sesión activa.
// - Si se usa una función, debe ser estable (definida fuera del componente o con useCallback); si no, se vuelven a pedir los datos en cada render.
export function useFetch(target) {
  const [data, setData] = useState(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);

  useEffect(() => {
    let isMounted = true;
    setLoading(true);
    setError(null);

    const execute = typeof target === 'function'
      ? target()
      : api.get(target);

    Promise.resolve(execute)
      .then((result) => {
        if (isMounted) {
          setData(result);
          setLoading(false);
        }
      })
      .catch((err) => {
        if (isMounted) {
          setError(err instanceof Error ? err.message : String(err));
          setLoading(false);
        }
      });

    return () => {
      isMounted = false;
    };
  }, [target]);

  return { loading, error, data };
}
