# auth

## Qué hace
Proporciona autenticación mediante tokens de sesión en cabecera Authorization y gestión de usuarios con roles admin y agente. Aporta a la aplicación el inicio de sesión global mediante activaSesion, la barra lateral con perfil y cierre de sesión, y la página de administración de usuarios en /usuarios.

## Endpoints
- POST /api/auth/login — Inicio de sesión con credenciales
- POST /api/auth/logout — Cierre de sesión y revocación
- GET /api/auth/yo — Obtención del usuario autenticado actual
- GET|POST|PUT /api/usuarios — Listado, creación y actualización de usuarios
- POST /api/usuarios/:id/clave — Cambio de contraseña de usuario

## Tablas
- usuarios — Cuentas de usuario con rol y credenciales
- sesiones — Sesiones activas con identificador de usuario

## Páginas
- /usuarios — Administración y alta de usuarios del sistema

## Roles
- admin — Gestión total de usuarios y configuración
- agente — Operador estándar del sistema

## Dependencias
- ninguno

## Puntos de ajuste
- ROLES en backend/src/modulos/auth/index.js y frontend/src/modulos/auth/modulo.jsx
- Usuarios iniciales en sembrar(db) en backend/src/modulos/auth/index.js

## Pruebas
- backend/tests/modulo-auth.test.js — Pruebas de autenticación, sesiones y gestión de usuarios
- frontend/tests/ModuloAuth.test.jsx — Pruebas de interfaz para gestión de usuarios y login
