import React, { useMemo } from 'react';
import { Pagina } from '../../components/layout/Pagina.jsx';
import { Seccion } from '../../components/layout/Seccion.jsx';
import { NavPatrones } from '../../components/layout/NavPatrones.jsx';
import { ProveedorSesion, RutaProtegida, useSesion } from '../../components/app/Sesion.jsx';
import { ErrorApi } from '../../services/api.js';

// Patrón de autenticación con roles. En una app real:
//   APP.autenticacion = true (app/navegacion.js) y App envuelve todo en ProveedorSesion + RutaProtegida;
//   backend: prepararAuth, crearUsuario, rutasAuth, requiereSesion y requiereRol (lib/auth.js).
// Aquí un cliente en memoria simula el backend. Usuarios de prueba:
//   admin@correo.cr / clave-admin-1 (admin) · agente@correo.cr / clave-agente-1 (agente)
const USUARIOS = {
  'admin@correo.cr': { clave: 'clave-admin-1', usuario: { id: 1, nombre: 'Daniela Mora', correo: 'admin@correo.cr', rol: 'admin' } },
  'agente@correo.cr': { clave: 'clave-agente-1', usuario: { id: 2, nombre: 'Esteban Rojas', correo: 'agente@correo.cr', rol: 'agente' } },
};

function Panel() {
  const { usuario, cerrar, tieneRol } = useSesion();
  return (
    <div className="formulario">
      <p>Sesión iniciada como <strong>{usuario.nombre}</strong> con rol <span className="insignia insignia-info">{usuario.rol}</span>.</p>
      <RutaProtegida roles={['admin']}>
        <div className="aviso aviso-exito">Solo el rol admin ve esta sección de administración.</div>
      </RutaProtegida>
      {!tieneRol('admin') && <p className="ayuda">Inicia sesión como admin para ver la sección de administración.</p>}
      <div><button type="button" className="btn btn-secundario" onClick={cerrar}>Cerrar sesión</button></div>
    </div>
  );
}

export default function PatronLogin() {
  const cliente = useMemo(() => {
    let actual = null;
    return {
      login: async (correo, clave) => {
        const registro = USUARIOS[correo.toLowerCase()];
        if (!registro || registro.clave !== clave) throw new ErrorApi('Correo o contraseña incorrectos', 401);
        actual = registro.usuario;
        return { token: `demo-${registro.usuario.id}`, usuario: registro.usuario };
      },
      logout: async () => { actual = null; },
      yo: async () => { if (!actual) throw new ErrorApi('Sin sesión', 401); return actual; },
    };
  }, []);

  return (
    <Pagina titulo="Inicio de sesión" descripcion="Patrón de autenticación: login, sesión, roles y secciones protegidas.">
      <NavPatrones />
      <Seccion titulo="Demostración" subtitulo="admin@correo.cr / clave-admin-1 · agente@correo.cr / clave-agente-1">
        <ProveedorSesion cliente={cliente}>
          <RutaProtegida>
            <Panel />
          </RutaProtegida>
        </ProveedorSesion>
      </Seccion>
    </Pagina>
  );
}
