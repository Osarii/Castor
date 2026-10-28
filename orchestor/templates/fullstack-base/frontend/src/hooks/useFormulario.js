import { useCallback, useState } from 'react';

// Estado de un formulario: valores, errores por campo (propios y del servidor) y envío.
//   const f = useFormulario({ inicial: { nombre: '', precio: '' }, validar: (v) => ({ nombre: v.nombre ? null : 'Obligatorio' }) });
//   <input value={f.valores.nombre} onChange={f.cambiar('nombre')} aria-invalid={Boolean(f.errores.nombre)} />
//   <form onSubmit={f.enviar(async (valores) => recurso.crear(valores))}>
// Si la acción lanza un ErrorApi con `campos`, esos errores se muestran en cada campo.
export function useFormulario({ inicial, validar } = {}) {
  const [valores, setValores] = useState(inicial);
  const [errores, setErrores] = useState({});
  const [enviando, setEnviando] = useState(false);

  const cambiar = useCallback((campo) => (evento) => {
    const valor = evento?.target ? (evento.target.type === 'checkbox' ? evento.target.checked : evento.target.value) : evento;
    setValores((v) => ({ ...v, [campo]: valor }));
    setErrores((e) => (e[campo] ? { ...e, [campo]: null } : e));
  }, []);

  const reiniciar = useCallback((nuevos = inicial) => {
    setValores(nuevos);
    setErrores({});
  }, [inicial]);

  const enviar = useCallback((accion) => async (evento) => {
    evento?.preventDefault?.();
    const propios = validar ? Object.fromEntries(Object.entries(validar(valores) || {}).filter(([, m]) => m)) : {};
    if (Object.keys(propios).length) {
      setErrores(propios);
      return false;
    }
    setEnviando(true);
    try {
      await accion(valores);
      return true;
    } catch (err) {
      if (err?.campos) setErrores(err.campos);
      return false;
    } finally {
      setEnviando(false);
    }
  }, [valores, validar]);

  const hayErrores = Object.values(errores).some(Boolean);

  return { valores, setValores, errores, setErrores, cambiar, enviar, enviando, reiniciar, hayErrores };
}

export default useFormulario;
