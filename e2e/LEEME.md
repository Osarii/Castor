# Prueba de punta a punta

Desde la raíz del repositorio:

```sh
bash e2e/correr.sh && cd prototipo && bun test ../e2e && bun run check
```

El script compila `servidor` y `castor-cuentas` en una carpeta temporal, crea dos cuentas y arranca Castor en `127.0.0.1` con bases temporales. Copia `sesiones/demo` y `sesiones/ferreteria` de la fase 3, las envía con `reuniones.py` y comprueba recepción, reenvío idempotente, hallazgos, aislamiento entre cuentas, aceptación, latido y búsqueda sin Ollama. Las respuestas HTTP reales quedan en `e2e/capturas/`; `capturas.test.ts` comprueba su adaptación a las pantallas mediante `mapeo.ts`.

Requiere `go`, `python3`, `curl` y `bun`, además de las carpetas de fases 2 y 3 en las rutas indicadas en `correr.sh`. No contacta servicios externos. La base de búsqueda temporal está vacía, por lo que `/search` debe devolver `hay_caso: false`.

No cubre la grabación real en Windows, Whisper ni la interfaz dentro de Tauri.
