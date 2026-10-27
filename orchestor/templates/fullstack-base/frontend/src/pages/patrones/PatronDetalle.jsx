import React from 'react';
import { Pagina, Seccion, NavPatrones } from '../../components/layout';
import { formatearMoneda } from '../../lib/formato.js';

const MOVIMIENTOS_HISTORIAL = [
  { id: 1, fecha: '24/10/2026', operacion: 'Despacho a puerto Moín', responsable: 'M. Gamboa', cambio: '-8 sacos', saldo: '32 sacos', tipo: 'salida' },
  { id: 2, fecha: '20/10/2026', operacion: 'Inspección de calidad ICAFE', responsable: 'R. Castro', cambio: '0 sacos', saldo: '40 sacos', tipo: 'auditoria' },
  { id: 3, fecha: '15/10/2026', operacion: 'Ingreso a bodega central Dota', responsable: 'J. Mora', cambio: '+40 sacos', saldo: '40 sacos', tipo: 'entrada' },
];

export function PatronDetalle() {
  const accionesCabecera = (
    <div className="grupo-botones">
      <button type="button" className="btn btn-secundario">
        Exportar ficha
      </button>
      <button type="button" className="btn btn-primario">
        Editar lote
      </button>
    </div>
  );

  return (
    <Pagina
      titulo="Expediente de lote: Café Geisha Dota"
      descripcion="Código de trazabilidad #CR-TAR-2026-09 · Finca Los Cedros, Santa María de Dota."
      acciones={accionesCabecera}
    >
      <NavPatrones />

      <div className="rejilla rejilla-2">
        <Seccion
          id="seccion-origen-cultivo"
          titulo="Datos de origen y cultivo"
          subtitulo="Información de trazabilidad agronómica y condiciones de altitud."
        >
          <dl className="lista-datos">
            <div className="item-dato">
              <dt className="item-dato-etiqueta">Productor / cooperativa</dt>
              <dd className="item-dato-valor">Coopetarrazú R.L.</dd>
            </div>
            <div className="item-dato">
              <dt className="item-dato-etiqueta">Finca y microcuenca</dt>
              <dd className="item-dato-valor">Los Cedros, Río Pirrís</dd>
            </div>
            <div className="item-dato">
              <dt className="item-dato-etiqueta">Variedad botánica</dt>
              <dd className="item-dato-valor">Geisha lavado artesanal</dd>
            </div>
            <div className="item-dato">
              <dt className="item-dato-etiqueta">Altitud de cosecha</dt>
              <dd className="item-dato-valor">1.850 msnm</dd>
            </div>
            <div className="item-dato">
              <dt className="item-dato-etiqueta">Puntuación de cata</dt>
              <dd className="item-dato-valor">88,5 SCAA (Taza especial)</dd>
            </div>
            <div className="item-dato">
              <dt className="item-dato-etiqueta">Certificación ambiental</dt>
              <dd className="item-dato-valor">
                <span className="insignia insignia-exito">Rainforest Alliance</span>
              </dd>
            </div>
          </dl>
        </Seccion>

        <Seccion
          id="seccion-comercial-stock"
          titulo="Información comercial y existencias"
          subtitulo="Condiciones de precio, disponibilidad física y valoración monetaria."
        >
          <dl className="lista-datos">
            <div className="item-dato">
              <dt className="item-dato-etiqueta">Sacos disponibles</dt>
              <dd className="item-dato-valor">32 sacos (69 kg c/u)</dd>
            </div>
            <div className="item-dato">
              <dt className="item-dato-etiqueta">Precio por quintal</dt>
              <dd className="item-dato-valor">{formatearMoneda(215000)}</dd>
            </div>
            <div className="item-dato">
              <dt className="item-dato-etiqueta">Valor total estimado</dt>
              <dd className="item-dato-valor">
                <strong className="dato-destacado">{formatearMoneda(6880000)}</strong>
              </dd>
            </div>
            <div className="item-dato">
              <dt className="item-dato-etiqueta">Periodo de cosecha</dt>
              <dd className="item-dato-valor">Enero – Marzo 2026</dd>
            </div>
            <div className="item-dato">
              <dt className="item-dato-etiqueta">Humedad de grano</dt>
              <dd className="item-dato-valor">10,8% (Rango óptimo)</dd>
            </div>
            <div className="item-dato">
              <dt className="item-dato-etiqueta">Estado de aduana</dt>
              <dd className="item-dato-valor">
                <span className="insignia insignia-info">Listo para exportación</span>
              </dd>
            </div>
          </dl>
        </Seccion>
      </div>

      <Seccion
        id="seccion-historial-movimientos"
        titulo="Historial de movimientos"
        subtitulo="Auditoría cronológica de ingresos, inspecciones y despachos del lote."
      >
        <div className="tabla-contenedor">
          <table className="tabla" aria-label="Historial de movimientos del lote">
            <thead>
              <tr>
                <th>Fecha</th>
                <th>Operación realizada</th>
                <th>Responsable</th>
                <th className="num">Cantidad</th>
                <th className="num">Saldo restante</th>
                <th>Tipo</th>
              </tr>
            </thead>
            <tbody>
              {MOVIMIENTOS_HISTORIAL.map((m) => (
                <tr key={m.id}>
                  <td><strong>{m.fecha}</strong></td>
                  <td>{m.operacion}</td>
                  <td>{m.responsable}</td>
                  <td className="num">{m.cambio}</td>
                  <td className="num">{m.saldo}</td>
                  <td>
                    {m.tipo === 'salida' ? (
                      <span className="insignia insignia-aviso">Despacho</span>
                    ) : m.tipo === 'entrada' ? (
                      <span className="insignia insignia-exito">Ingreso</span>
                    ) : (
                      <span className="insignia insignia-info">Control</span>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </Seccion>
    </Pagina>
  );
}

export default PatronDetalle;
