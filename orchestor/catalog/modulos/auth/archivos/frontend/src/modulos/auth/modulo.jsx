import React, { useState } from 'react';
import { Pagina } from '../../components/layout/Pagina.jsx';
import { Seccion } from '../../components/layout/Seccion.jsx';
import { TablaRecurso } from '../../components/layout/TablaRecurso.jsx';
import { CampoSelect } from '../../components/layout/CampoSelect.jsx';
import { Dialogo } from '../../components/layout/Dialogo.jsx';
import { RutaProtegida } from '../../components/app/Sesion.jsx';
import { useRecurso } from '../../hooks/useRecurso.js';
import { useFormulario } from '../../hooks/useFormulario.js';
import { recursoApi } from '../../services/api.js';

// Módulo auth (catálogo de Castor): activa el inicio de sesión en toda la app y agrega
// la gestión de usuarios para el rol admin. Roles: admin y agente (ver backend ROLES).
export const ROLES = [{ value: 'admin', label: 'Administración' }, { value: 'agente', label: 'Agente' }];
const usuariosApi = recursoApi('/api/usuarios');
const VACIO = { nombre: '', correo: '', rol: 'agente', clave: '' };

function FormularioUsuario({ onGuardar, onCancelar }) {
  const f = useFormulario({
    inicial: VACIO,
    validar: (v) => ({
      nombre: !v.nombre.trim() ? 'Escribe el nombre' : null,
      correo: !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(v.correo) ? 'Escribe un correo válido' : null,
      clave: v.clave.length < 8 ? 'Mínimo 8 caracteres' : null,
    }),
  });
  const campo = (id, etiqueta, tipo = 'text') => (
    <div className="campo">
      <label className="etiqueta" htmlFor={`usuario-${id}`}>{etiqueta}<span className="campo-requerido" aria-hidden="true">*</span></label>
      <input id={`usuario-${id}`} type={tipo} className="input" value={f.valores[id]} onChange={f.cambiar(id)} aria-invalid={Boolean(f.errores[id])} aria-describedby={f.errores[id] ? `usuario-${id}-error` : undefined} />
      {f.errores[id] && <span id={`usuario-${id}-error`} className="mensaje-error" role="alert">{f.errores[id]}</span>}
    </div>
  );
  return (
    <form className="formulario" noValidate onSubmit={f.enviar(onGuardar)}>
      {campo('nombre', 'Nombre')}
      {campo('correo', 'Correo', 'email')}
      <CampoSelect label="Rol" required placeholder={null} opciones={ROLES} value={f.valores.rol} onChange={f.cambiar('rol')} error={f.errores.rol} />
      {campo('clave', 'Contraseña inicial', 'password')}
      <div className="tarjeta-pie">
        <button type="button" className="btn btn-secundario" onClick={onCancelar}>Cancelar</button>
        <button type="submit" className="btn btn-primario" disabled={f.enviando}>Crear usuario</button>
      </div>
    </form>
  );
}

export function PaginaUsuarios() {
  const usuarios = useRecurso(usuariosApi, { nombre: 'Usuario', ordenInicial: 'nombre' });
  const [creando, setCreando] = useState(false);
  return (
    <RutaProtegida roles={['admin']}>
      <Pagina
        titulo="Usuarios"
        descripcion="Personas con acceso a la app y su rol."
        acciones={<button type="button" className="btn btn-primario" onClick={() => setCreando(true)}>Nuevo usuario</button>}
      >
        <Seccion titulo="Usuarios registrados">
          <TablaRecurso
            recurso={usuarios}
            etiqueta="Usuarios"
            placeholderBusqueda="Buscar por nombre o correo"
            columnas={[
              { clave: 'nombre', titulo: 'Nombre', ordenable: true },
              { clave: 'correo', titulo: 'Correo' },
              { clave: 'rol', titulo: 'Rol', ordenable: true, render: (u) => ROLES.find((r) => r.value === u.rol)?.label || u.rol },
              { clave: 'activo', titulo: 'Estado', render: (u) => <span className={`insignia ${u.activo ? 'insignia-exito' : 'insignia-neutra'}`}>{u.activo ? 'Activo' : 'Inactivo'}</span> },
            ]}
            acciones={(u) => (
              <button type="button" className="btn btn-sm btn-secundario" aria-label={`${u.activo ? 'Desactivar' : 'Activar'} a ${u.nombre}`} onClick={() => usuarios.actualizar(u.id, { activo: !u.activo })}>
                {u.activo ? 'Desactivar' : 'Activar'}
              </button>
            )}
          />
        </Seccion>
        <Dialogo abierto={creando} titulo="Nuevo usuario" onCerrar={() => setCreando(false)}>
          {creando && <FormularioUsuario onCancelar={() => setCreando(false)} onGuardar={async (v) => { await usuarios.crear(v); setCreando(false); }} />}
        </Dialogo>
      </Pagina>
    </RutaProtegida>
  );
}

export default {
  id: 'auth',
  activaSesion: true,
  rutas: [{ path: '/usuarios', element: <PaginaUsuarios /> }],
  navegacion: { grupo: 'Administración', enlaces: [{ to: '/usuarios', etiqueta: 'Usuarios', icono: 'usuarios', roles: ['admin'] }] },
};
