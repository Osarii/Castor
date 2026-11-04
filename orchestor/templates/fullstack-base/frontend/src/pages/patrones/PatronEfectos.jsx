// Inspirado en Magic UI, MIT, https://magicui.design
import React, { useEffect, useState } from 'react';
import { useSearchParams } from 'react-router-dom';
import { Pagina } from '../../components/layout/Pagina.jsx';
import { Seccion } from '../../components/layout/Seccion.jsx';
import { NavPatrones } from '../../components/layout/NavPatrones.jsx';
import { APP } from '../../app/navegacion.js';
import {
  Contador,
  BordeLuz,
  TarjetaFoco,
  Aparecer,
  RejillaBento,
  TarjetaBento,
  ListaAnimada,
  Marquesina,
  FondoPatron,
  TextoBrillo,
  TextoDegradado,
} from '../../components/efectos/index.js';

export const CATALOGO_PALETAS = [
  { id: 'violeta', nombre: 'Violeta', uso: 'Por defecto · SaaS, productividad y soporte', coolors: 'https://coolors.co/585cd1-484cb8-3730a3-8b8ff0-c7d2fe', origen: 'Armada a mano a partir de los hex base de tokens.css' },
  { id: 'oceano', nombre: 'Océano', uso: 'Fría · Finanzas, logística, banca y salud', coolors: 'https://coolors.co/0369a1-075985-38bdf8-bae6fd-475569', origen: 'Armada a mano a partir de estos hex' },
  { id: 'bosque', nombre: 'Bosque', uso: 'Sobria · Agroindustria, cooperativas y campo', coolors: 'https://coolors.co/15803d-166534-4ade80-bbf7d0-4d5d53', origen: 'Armada a mano a partir de estos hex' },
  { id: 'arena', nombre: 'Arena', uso: 'Cálida · Comercio, gastronomía y hotelería', coolors: 'https://coolors.co/b45309-92400e-f59e0b-fde68a-57534e', origen: 'Armada a mano a partir de estos hex' },
  { id: 'pastel-menta', nombre: 'Pastel menta', uso: 'Pastel · Clínicas, bienestar y educación', coolors: 'https://coolors.co/95d5b2-74c69d-d8f3dc-1b4332-52796f', origen: 'Armada a mano a partir de estos hex' },
  { id: 'pastel-lavanda', nombre: 'Pastel lavanda', uso: 'Pastel · Estudios creativos, eventos y cultura', coolors: 'https://coolors.co/c8b6ff-b8c0ff-e7c6ff-3c096c-5a527a', origen: 'Armada a mano a partir de estos hex' },
  { id: 'coral', nombre: 'Coral', uso: 'Vibrante · Marketing, entregas y deportes', coolors: 'https://coolors.co/be123c-9f1239-fb7185-fecdd3-57534e', origen: 'Armada a mano a partir de estos hex' },
];

const ALERTAS_DEMO = [
  { id: 'a1', titulo: 'Lote #408 aprobado en catación', descripcion: '87,5 puntos · Cooperativa de Tarrazú', meta: 'Hace 2 min', tono: 'exito' },
  { id: 'a2', titulo: 'Ticket #119 próximo a vencer SLA', descripcion: 'Soporte prioritario · Hospital San Rafael', meta: 'Hace 8 min', tono: 'aviso' },
  { id: 'a3', titulo: 'Pago conciliado en colones', descripcion: 'Factura FAC-0204 · ₡1 450 000', meta: 'Hace 15 min', tono: 'acento' },
];

const ETIQUETAS_MARQUESINA = [
  'San José · Operativo',
  'Alajuela · 99,8 % SLA',
  'Cartago · 42 entregas hoy',
  'Heredia · Sin incidentes',
  'Pérez Zeledón · Cosecha activa',
  'Guanacaste · Ruta al día',
];

export default function PatronEfectos() {
  const [searchParams] = useSearchParams();
  const paletaUrl = searchParams.get('paleta');
  const [paleta, setPaleta] = useState(() => {
    const inicial = (paletaUrl && CATALOGO_PALETAS.some((p) => p.id === paletaUrl))
      ? paletaUrl
      : (typeof document !== 'undefined' && document.documentElement.getAttribute('data-paleta')) || APP.paleta || 'violeta';
    if (typeof document !== 'undefined') {
      document.documentElement.setAttribute('data-paleta', inicial);
    }
    return inicial;
  });

  useEffect(() => {
    if (typeof document !== 'undefined') {
      document.documentElement.setAttribute('data-paleta', paleta);
    }
  }, [paleta]);

  useEffect(() => () => {
    if (typeof document !== 'undefined') {
      document.documentElement.setAttribute('data-paleta', APP.paleta || 'violeta');
    }
  }, []);

  return (
    <Pagina
      titulo="Efectos y paletas"
      descripcion="Catálogo visual inspirado en Magic UI (MIT) con utilidades de Tailwind y paletas verificadas para contraste WCAG AA."
      acciones={<TextoBrillo velocidad="media">Style Pack G24</TextoBrillo>}
    >
      <NavPatrones />

      <Seccion
        titulo="Selector de paletas en vivo"
        subtitulo="Cambia data-paleta en <html> y la restaura a APP.paleta al salir; todas las superficies y contrastes cumplen WCAG AA (>= 4.5:1)"
      >
        <div className="vitrina-paletas grid grid-cols-[repeat(auto-fit,minmax(210px,1fr))] gap-3" role="group" aria-label="Paletas de color">
          {CATALOGO_PALETAS.map((item) => (
            <button
              key={item.id}
              type="button"
              className="vitrina-paleta-btn flex flex-col items-start gap-2 p-4 rounded-md border border-borde bg-superficie text-texto text-left cursor-pointer transition-[transform,opacity] duration-150 hover:-translate-y-px aria-pressed:border-acento aria-pressed:bg-acento-suave motion-reduce:transition-none"
              aria-pressed={paleta === item.id}
              onClick={() => setPaleta(item.id)}
            >
              <span className="vitrina-paleta-cabecera flex items-center justify-between w-full gap-2">
                <span className="vitrina-paleta-nombre font-semibold text-sm">{item.nombre}</span>
                <span className="vitrina-paleta-muestras inline-flex items-center gap-1.5" aria-hidden="true">
                  <span
                    className="vitrina-muestra w-3.5 h-3.5 rounded-full border border-borde-fuerte"
                    data-paleta-muestra={item.id}
                  />
                </span>
              </span>
              <span className="vitrina-paleta-uso text-xs text-texto-secundario">{item.uso}</span>
            </button>
          ))}
        </div>
      </Seccion>

      <Aparecer direccion="arriba" duracion="media">
        <BordeLuz velocidad="media" tono="acento">
          <div className="tarjeta-cabecera">
            <div>
              <h2 className="tarjeta-titulo">
                <TextoDegradado variante="acento">Experiencia visual de primer nivel</TextoDegradado>
              </h2>
              <p className="tarjeta-subtitulo">
                Combinación de Aparecer, BordeLuz, TextoDegradado, TextoBrillo y Contador con utilidades de Tailwind conectadas a los tokens.
              </p>
            </div>
            <button type="button" className="btn btn-primario">Acción principal</button>
          </div>
          <div className="vitrina-contadores grid grid-cols-[repeat(auto-fit,minmax(180px,1fr))] gap-4">
            <div className="vitrina-contador-tarjeta flex flex-col gap-1 p-4 rounded-md bg-superficie-2 border border-borde-suave">
              <span className="tarjeta-subtitulo">Solicitudes resueltas</span>
              <Contador className="vitrina-contador-cifra text-2xl" valor={1480} tono="acento" />
            </div>
            <div className="vitrina-contador-tarjeta flex flex-col gap-1 p-4 rounded-md bg-superficie-2 border border-borde-suave">
              <span className="tarjeta-subtitulo">Cumplimiento de SLA</span>
              <Contador className="vitrina-contador-cifra text-2xl" valor={99.4} decimales={1} sufijo=" %" tono="exito" />
            </div>
            <div className="vitrina-contador-tarjeta flex flex-col gap-1 p-4 rounded-md bg-superficie-2 border border-borde-suave">
              <span className="tarjeta-subtitulo">Ahorro mensual</span>
              <Contador className="vitrina-contador-cifra text-2xl" valor={3250000} prefijo="₡" tono="apoyo" />
            </div>
          </div>
        </BordeLuz>
      </Aparecer>

      <Seccion titulo="Rejilla Bento y Tarjeta con foco" subtitulo="Distribución asimétrica (RejillaBento) y foco que sigue al puntero (TarjetaFoco)">
        <RejillaBento columnas="3">
          <TarjetaBento
            span="2"
            tono="acento"
            insignia="Destacado"
            titulo="Centro de operaciones en tiempo real"
            descripcion="Las tarjetas Bento permiten destacar el flujo principal ocupando 2 o 3 columnas en escritorio."
          >
            <Marquesina items={ETIQUETAS_MARQUESINA} velocidad="media" />
          </TarjetaBento>
          <TarjetaBento
            span="1"
            tono="apoyo"
            insignia="Foco interactivo"
            titulo="Seguimiento del cursor"
            descripcion="Pasa el puntero sobre la tarjeta inferior para activar el foco radial."
          >
            <TarjetaFoco
              titulo="TarjetaFoco activa"
              subtitulo="Iluminación por zonas sin estilos en línea"
              tono="acento"
              intensidad="alta"
            >
              <p className="tarjeta-subtitulo">Resalta indicadores clave o accesos directos.</p>
            </TarjetaFoco>
          </TarjetaBento>
        </RejillaBento>
      </Seccion>

      <div className="rejilla rejilla-2">
        <Seccion titulo="Lista animada de eventos" subtitulo="Entrada escalonada ideal para alertas y bitácoras (ListaAnimada)">
          <ListaAnimada items={ALERTAS_DEMO} velocidad="media" />
        </Seccion>

        <Seccion titulo="Fondos con patrón" subtitulo="Variantes de puntos, cuadrícula y hexágonos con máscara radial (FondoPatron)">
          <div className="vitrina-patrones-rejilla grid grid-cols-[repeat(auto-fit,minmax(220px,1fr))] gap-4">
            <FondoPatron variante="puntos" mascara="radial" tono="acento">
              <h3 className="tarjeta-titulo">Patrón de puntos</h3>
              <p className="tarjeta-subtitulo">data-variante=&quot;puntos&quot;</p>
            </FondoPatron>
            <FondoPatron variante="cuadricula" mascara="radial" tono="secundario">
              <h3 className="tarjeta-titulo">Cuadrícula técnica</h3>
              <p className="tarjeta-subtitulo">data-variante=&quot;cuadricula&quot;</p>
            </FondoPatron>
            <FondoPatron variante="hexagonos" mascara="arriba" tono="acento">
              <h3 className="tarjeta-titulo">Malla hexagonal</h3>
              <p className="tarjeta-subtitulo">data-variante=&quot;hexagonos&quot;</p>
            </FondoPatron>
          </div>
        </Seccion>
      </div>
    </Pagina>
  );
}
