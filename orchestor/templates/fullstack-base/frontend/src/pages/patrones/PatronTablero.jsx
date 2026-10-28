import React, { useMemo, useState } from 'react';
import { Pagina } from '../../components/layout/Pagina.jsx';
import { Seccion } from '../../components/layout/Seccion.jsx';
import { Metricas } from '../../components/layout/Metricas.jsx';
import { NavPatrones } from '../../components/layout/NavPatrones.jsx';
import { ListaPendientes } from '../../components/layout/ListaPendientes.jsx';
import { Segmentado } from '../../components/layout/Segmentado.jsx';
import { GraficoArea } from '../../components/graficos/GraficoArea.jsx';
import { GraficoBarras } from '../../components/graficos/GraficoBarras.jsx';
import { Icono } from '../../components/icons/Icono.jsx';
import { formatearMoneda, formatearNumero } from '../../lib/formato.js';
import { saludoSegunHora } from '../../lib/saludo.js';

// Datos de ejemplo deterministas (sin aleatoriedad) de una cooperativa cafetalera de Tarrazú.
function serieDiaria(dias, base, amplitud, fase) {
  return Array.from({ length: dias }, (_, i) => {
    const fecha = new Date(2026, 9, 27 - (dias - 1 - i));
    const valor = Math.round(base + amplitud * Math.sin(i / 2.3 + fase) + amplitud * 0.45 * Math.cos(i / 1.1));
    return {
      etiqueta: new Intl.DateTimeFormat('es-CR', { day: 'numeric', month: 'short' }).format(fecha).replace(/\./g, ''),
      valor: Math.max(0, valor),
    };
  });
}

const SERIES = {
  ventas: { 7: serieDiaria(7, 3200000, 900000, 0.4), 30: serieDiaria(30, 3000000, 1100000, 0.4) },
  entregas: { 7: serieDiaria(7, 42, 12, 1.2), 30: serieDiaria(30, 38, 14, 1.2) },
};

// Puntaje de taza (cata) de los lotes recibidos: de 70 a 95 puntos.
const LOTES_POR_PUNTAJE = Array.from({ length: 26 }, (_, i) => {
  const puntaje = 70 + i;
  const cantidad = Math.round(4 + 26 * Math.exp(-((puntaje - 84) ** 2) / 22));
  let tono = 'neutro';
  if (puntaje >= 86) tono = 'exito';
  else if (puntaje >= 80) tono = 'acento';
  return { etiqueta: String(puntaje), valor: cantidad, tono };
});

const PENDIENTES = [
  { id: 'p1', icono: 'alerta', tono: 'aviso', titulo: '6 lotes esperan cata', descripcion: 'Recibidos ayer en el beneficio de San Marcos' },
  { id: 'p2', icono: 'dinero', tono: 'acento', titulo: '3 pagos a productores por aprobar', descripcion: 'Total ₡4 120 000,00 · vencen el viernes' },
  { id: 'p3', icono: 'paquete', tono: 'exito', titulo: '2 contenedores listos para exportar', descripcion: 'Puerto Limón · salida el 30 oct' },
  { id: 'p4', icono: 'documento', tono: 'error', titulo: '1 certificado de origen vencido', descripcion: 'Finca La Pastora · renovar antes de embarcar' },
];

export default function PatronTablero() {
  const [serie, setSerie] = useState('ventas');
  const [dias, setDias] = useState(30);
  const datos = SERIES[serie][dias];
  const total = useMemo(() => datos.reduce((suma, d) => suma + d.valor, 0), [datos]);
  const formato = serie === 'ventas' ? (n) => formatearMoneda(n) : (n) => formatearNumero(Math.round(n));
  const formatoEje = serie === 'ventas' ? (n) => `₡${formatearNumero(Math.round(n / 1000000))} M` : (n) => formatearNumero(Math.round(n));

  const metricas = [
    { etiqueta: 'Café recibido', numero: 1284, formato: (n) => `${formatearNumero(Math.round(n))} fan.`, icono: 'paquete', tono: 'exito', serie: [30, 34, 31, 38, 42, 40, 46], tendencia: { valor: '+8%', tipo: 'exito', etiqueta: 'vs semana anterior' } },
    { etiqueta: 'Pagado a productores', numero: 18450000, formato: (n) => formatearMoneda(Math.round(n)), icono: 'dinero', tono: 'acento', serie: [12, 14, 13, 16, 15, 18, 19], detalle: 'Este mes' },
    { etiqueta: 'Lotes rechazados', numero: 3.2, formato: (n) => `${n.toFixed(1).replace('.', ',')} %`, icono: 'alerta', tono: 'error', serie: [5, 4.6, 4.8, 4, 3.6, 3.4, 3.2], tendencia: { valor: '-0,8 pts', tipo: 'exito', etiqueta: 'meta < 3 %' } },
    { etiqueta: 'Productores activos', numero: 212, formato: (n) => formatearNumero(Math.round(n)), icono: 'usuarios', tono: 'info', serie: [198, 200, 203, 205, 207, 210, 212], detalle: 'Tarrazú y Dota' },
  ];

  return (
    <Pagina
      titulo={`${saludoSegunHora()}, Daniela`}
      descripcion="Resumen de la cosecha 2026-2027: recibido, pagado y calidad de los lotes."
      acciones={(
        <>
          <button type="button" className="btn btn-secundario"><Icono nombre="documento" tamano={16} />Exportar</button>
          <button type="button" className="btn btn-primario"><Icono nombre="mas" tamano={16} />Registrar entrega</button>
        </>
      )}
    >
      <NavPatrones />

      <div className="tablero-principal">
        <Seccion
          titulo={serie === 'ventas' ? 'Ventas de café' : 'Entregas de productores'}
          subtitulo={`${formato(total)} en los últimos ${dias} días`}
          acciones={(
            <>
              <Segmentado
                etiqueta="Serie del gráfico"
                valor={serie}
                onCambio={setSerie}
                opciones={[{ valor: 'ventas', etiqueta: 'Ventas' }, { valor: 'entregas', etiqueta: 'Entregas' }]}
              />
              <Segmentado
                etiqueta="Periodo"
                valor={dias}
                onCambio={setDias}
                opciones={[{ valor: 7, etiqueta: '7 d' }, { valor: 30, etiqueta: '30 d' }]}
              />
            </>
          )}
        >
          <GraficoArea
            key={`${serie}-${dias}`}
            datos={datos}
            formato={formatoEje}
            formatoDetalle={formato}
            titulo={serie === 'ventas' ? 'Ventas diarias de café' : 'Entregas diarias de productores'}
            resumen={`Total de ${formato(total)} en ${dias} días.`}
          />
        </Seccion>

        <Seccion titulo="Requiere atención" subtitulo={`${PENDIENTES.length} pendientes`}>
          <ListaPendientes items={PENDIENTES} />
        </Seccion>
      </div>

      <Metricas metricas={metricas} />

      <Seccion titulo="Calidad de los lotes" subtitulo="Lotes por puntaje de taza en la cosecha actual">
        <GraficoBarras
          datos={LOTES_POR_PUNTAJE}
          titulo="Lotes por puntaje de taza"
          resumen="La mayoría de los lotes está entre 82 y 86 puntos; los de 86 o más son de especialidad."
          umbrales={[{ indice: 10, etiqueta: '80', tono: 'acento' }, { indice: 16, etiqueta: '86', tono: 'exito' }]}
          cadaEtiqueta={5}
        />
        <p className="grafico-nota">
          Desde 80 puntos el lote se vende como café de calidad; desde 86 entra al programa de especialidad.
        </p>
      </Seccion>
    </Pagina>
  );
}
