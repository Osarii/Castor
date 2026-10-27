import React, { useState } from 'react';
import {
  CabeceraPagina,
  FormularioSecciones,
  FormularioSeccion,
  CampoSelect,
  NavPatrones,
} from '../../components/layout';

const REGIONES_CR = [
  { value: 'santos', label: 'Zona de Los Santos' },
  { value: 'valle-central', label: 'Valle Central' },
  { value: 'huetar-norte', label: 'Región Huetar Norte' },
  { value: 'brunca', label: 'Región Brunca' },
];

const MONEDAS = [
  { value: 'CRC', label: 'Colón costarricense (CRC)' },
  { value: 'USD', label: 'Dólar estadounidense (USD)' },
];

const PUERTOS = [
  { value: 'moin', label: 'Terminal Moín (Limón, Caribe)' },
  { value: 'caldera', label: 'Puerto Caldera (Esparza, Pacífico)' },
];

export function PatronFormularioSecciones() {
  const [nombreCoop, setNombreCoop] = useState('CoopeTarrazú R.L.');
  const [cedula, setCedula] = useState('3-004-045123');
  const [region, setRegion] = useState('santos');
  const [moneda, setMoneda] = useState('CRC');
  const [umbralStock, setUmbralStock] = useState('20');
  const [puerto, setPuerto] = useState('moin');
  const [guardado, setGuardado] = useState(false);

  const handleSubmit = (e) => {
    e.preventDefault();
    setGuardado(true);
    setTimeout(() => setGuardado(false), 3000);
  };

  return (
    <div className="pagina">
      <CabeceraPagina
        migas={[
          { texto: 'Inicio', to: '/' },
          { texto: 'Patrones', to: '/patrones/listado' },
          { texto: 'Formulario en secciones' },
        ]}
        titulo="Configuración operativa de la cooperativa"
        descripcion="Adaptación del patrón de formularios por secciones de shadcn/ui: grupos conceptuales con contexto a la izquierda y controles a la derecha."
        acciones={
          <div className="grupo-botones">
            <button type="button" className="btn btn-secundario">
              Descartar
            </button>
            <button type="submit" form="form-configuracion" className="btn btn-primario">
              Guardar configuración
            </button>
          </div>
        }
      />

      <NavPatrones />

      {guardado && (
        <div className="aviso aviso-exito" role="status">
          <span>Configuración guardada correctamente en el sistema.</span>
        </div>
      )}

      <div className="tarjeta">
        <FormularioSecciones id="form-configuracion" onSubmit={handleSubmit}>
          <FormularioSeccion
            id="seccion-datos-organizacion"
            titulo="Identificación de la organización"
            descripcion="Información legal y sede agrícola registrada para trámites de aduana y denominación de origen."
          >
            <div className="campo">
              <label className="etiqueta" htmlFor="campo-nombre-cooperativa">
                Nombre de la organización
              </label>
              <input
                id="campo-nombre-cooperativa"
                className="input"
                type="text"
                value={nombreCoop}
                onChange={(e) => setNombreCoop(e.target.value)}
                required
              />
            </div>

            <div className="campo">
              <label className="etiqueta" htmlFor="campo-cedula-juridica">
                Cédula jurídica
              </label>
              <input
                id="campo-cedula-juridica"
                className="input"
                type="text"
                value={cedula}
                onChange={(e) => setCedula(e.target.value)}
                required
              />
            </div>

            <CampoSelect
              id="campo-region-agricola"
              label="Región agrícola principal"
              opciones={REGIONES_CR}
              value={region}
              onChange={(e) => setRegion(e.target.value)}
              placeholder="Selecciona una región…"
              required
            />
          </FormularioSeccion>

          <FormularioSeccion
            id="seccion-preferencias-inventario"
            titulo="Gestión de existencias y moneda"
            descripcion="Parámetros contables para el cálculo automático de valoraciones y alertas tempranas de reabastecimiento."
          >
            <CampoSelect
              id="campo-moneda-base"
              label="Moneda base para facturación"
              opciones={MONEDAS}
              value={moneda}
              onChange={(e) => setMoneda(e.target.value)}
              placeholder="Selecciona moneda…"
              required
            />

            <div className="campo">
              <label className="etiqueta" htmlFor="campo-umbral-stock">
                Umbral para alerta de stock bajo (unidades)
              </label>
              <input
                id="campo-umbral-stock"
                className="input"
                type="number"
                min="1"
                value={umbralStock}
                onChange={(e) => setUmbralStock(e.target.value)}
                required
              />
            </div>
          </FormularioSeccion>

          <FormularioSeccion
            id="seccion-logistica-despacho"
            titulo="Logística de exportación"
            descripcion="Punto marítimo de salida y condiciones de entrega para contratos internacionales de café y frutas."
          >
            <CampoSelect
              id="campo-puerto-despacho"
              label="Terminal portuaria predeterminada"
              opciones={PUERTOS}
              value={puerto}
              onChange={(e) => setPuerto(e.target.value)}
              placeholder="Selecciona terminal…"
              required
            />
          </FormularioSeccion>

          <div className="tarjeta-pie">
            <button type="submit" className="btn btn-primario">
              Guardar configuración
            </button>
          </div>
        </FormularioSecciones>
      </div>
    </div>
  );
}

export default PatronFormularioSecciones;
