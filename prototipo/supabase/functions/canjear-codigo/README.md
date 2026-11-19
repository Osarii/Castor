# Desplegar la Edge Function `canjear-codigo`

Esta función permite que el celular del FDE canjee un código QR de un solo uso generado por Castor de escritorio, sin escribir contraseñas.

Supabase inyecta automáticamente `SUPABASE_URL` y `SUPABASE_SERVICE_ROLE_KEY` en el entorno de la función: **no necesitas crear secretos manuales**.

## Opción 1 · Con Supabase CLI (recomendada)

Desde `prototipo/`:

```bash
supabase login
supabase functions deploy canjear-codigo --no-verify-jwt --project-ref gtfgzdrdlaviiflsxanb
```

> Nota: `--no-verify-jwt` es obligatorio porque el celular aún no tiene sesión cuando escanea el QR.

## Opción 2 · Desde el panel web de Supabase

1. Abre tu proyecto en el panel de Supabase (`gtfgzdrdlaviiflsxanb`).
2. Ve a **Edge Functions** → **Deploy a new function** → **Via Editor**.
3. Ponle el nombre exacto: `canjear-codigo`.
4. Copia y pega el contenido de `supabase/functions/canjear-codigo/index.ts`.
5. Desactiva **Verify JWT with legacy secret** (o configura acceso público sin JWT) y haz clic en **Deploy**.
