// Inspirado en Magic UI (Blur Fade), MIT, https://magicui.design/docs/components/blur-fade
import React, { useEffect, useRef, useState } from 'react';

function soportaObservadorAnimado() {
  return typeof window !== 'undefined'
    && typeof window.IntersectionObserver === 'function'
    && typeof window.matchMedia === 'function'
    && !window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

export function Aparecer({
  children,
  direccion = 'arriba',
  demora = '0',
  duracion = 'media',
  className = '',
  ...resto
}) {
  const ref = useRef(null);
  const [visible, setVisible] = useState(() => !soportaObservadorAnimado());

  useEffect(() => {
    if (!soportaObservadorAnimado() || !ref.current) {
      setVisible(true);
      return undefined;
    }
    const observador = new window.IntersectionObserver(
      (entradas) => {
        if (entradas.some((e) => e.isIntersecting)) {
          setVisible(true);
          observador.disconnect();
        }
      },
      { threshold: 0.1 }
    );
    observador.observe(ref.current);
    return () => observador.disconnect();
  }, []);

  return (
    <div
      ref={ref}
      className={`efecto-aparecer relative opacity-100 translate-x-0 translate-y-0 scale-100 transition-[opacity,transform] duration-[420ms] ease-out data-[duracion=rapida]:duration-[240ms] data-[duracion=lenta]:duration-[680ms] data-[demora=1]:delay-[90ms] data-[demora=2]:delay-[180ms] data-[demora=3]:delay-[270ms] data-[visible=false]:opacity-0 data-[visible=false]:scale-[0.985] data-[visible=false]:data-[direccion=arriba]:translate-y-3.5 data-[visible=false]:data-[direccion=abajo]:-translate-y-3.5 data-[visible=false]:data-[direccion=izquierda]:translate-x-4 data-[visible=false]:data-[direccion=derecha]:-translate-x-4 motion-reduce:transition-none motion-reduce:opacity-100 motion-reduce:translate-x-0 motion-reduce:translate-y-0 motion-reduce:scale-100 ${className}`.trim()}
      data-visible={visible ? 'true' : 'false'}
      data-direccion={direccion}
      data-demora={String(demora)}
      data-duracion={duracion}
      {...resto}
    >
      <span
        className="efecto-aparecer-velo absolute inset-0 pointer-events-none opacity-0 transition-opacity duration-[420ms] motion-reduce:transition-none"
        aria-hidden="true"
      />
      <div className="efecto-aparecer-contenido">{children}</div>
    </div>
  );
}

export default Aparecer;
