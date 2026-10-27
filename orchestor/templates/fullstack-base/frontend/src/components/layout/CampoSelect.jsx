import React, { useId } from 'react';

export function CampoSelect({
  label,
  name,
  id,
  opciones = [],
  value,
  onChange,
  placeholder = 'Selecciona…',
  error,
  ayuda,
  required = false,
  disabled = false,
  className = '',
  ...resto
}) {
  const generatedId = useId();
  const selectId = id || generatedId;
  const errorId = error ? `${selectId}-error` : undefined;
  const ayudaId = ayuda ? `${selectId}-ayuda` : undefined;

  const describedBy = [errorId, ayudaId].filter(Boolean).join(' ') || undefined;

  return (
    <div className={`campo ${className}`.trim()}>
      <label className="etiqueta" htmlFor={selectId}>
        {label}
        {required && <span className="campo-requerido" aria-hidden="true">*</span>}
      </label>
      <select
        id={selectId}
        name={name}
        className={`select ${error ? 'select-error' : ''}`.trim()}
        value={value}
        onChange={onChange}
        required={required}
        disabled={disabled}
        aria-invalid={error ? 'true' : undefined}
        aria-describedby={describedBy}
        {...resto}
      >
        {placeholder !== null && (
          <option value="">{placeholder}</option>
        )}
        {opciones.map((opt, index) => {
          const val = opt.value !== undefined ? opt.value : opt.id;
          const texto = opt.label !== undefined ? opt.label : opt.nombre || opt.texto;
          return (
            <option key={opt.key || val || index} value={val}>
              {texto}
            </option>
          );
        })}
      </select>
      {error && (
        <span id={errorId} className="mensaje-error" role="alert">
          {error}
        </span>
      )}
      {!error && ayuda && (
        <span id={ayudaId} className="ayuda">
          {ayuda}
        </span>
      )}
    </div>
  );
}

export default CampoSelect;
