# Desplegar la Edge Function `canjear-codigo`

Esta función permite que el celular del FDE canjee un código QR de un solo uso generado por Castor de escritorio, sin escribir contraseñas.

Supabase inyecta automáticamente `SUPABASE_URL` y `SUPABASE_SERVICE_ROLE_KEY` en el entorno de la función.

## Despliegue con Supabase CLI

Usa el CLI desde el checkout para incluir el módulo compartido en el paquete de la función. Configura `CASTOR_ORIGENES_PERMITIDOS` con los orígenes exactos de los clientes antes del despliegue. Consulta [Seguridad de Castor](../../../../docs/README-SEGURIDAD.md#configurar-los-orígenes-de-supabase).

Desde `prototipo/`:

```bash
supabase login
supabase functions deploy canjear-codigo --no-verify-jwt --project-ref gtfgzdrdlaviiflsxanb
```

> Nota: `--no-verify-jwt` es obligatorio porque el celular aún no tiene sesión cuando escanea el QR.

## Límites de la función

El endpoint acepta un objeto JSON de hasta 4 KiB y admite cinco intentos por IP cada minuto por instancia. El control cuenta cada solicitud antes de leer su cuerpo. El código se consume una sola vez mediante una actualización condicional en Supabase.
