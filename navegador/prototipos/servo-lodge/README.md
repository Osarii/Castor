# Lodge + Servo (prueba aislada)

Este prototipo abre Servo 0.8.0 en una ventana Winit independiente y acepta una URL como argumento. El botón **Probar Servo** de Lodge pasa la dirección actual al ejecutable.

## Compilar y abrir

Desde `navegador/prototipos/servo-lodge`:

```powershell
cargo build
```

Luego inicia Lodge con su feature del navegador:

```powershell
cargo run --manifest-path ../../host-native/Cargo.toml --features navegador
```

Abre Lodge y pulsa **Probar Servo**. También se puede probar directamente:

```powershell
target/debug/lodge-servo-prototype.exe https://example.org/
```

El botón busca la compilación de desarrollo en `target/debug`; después de cambiar el perfil a `release`, el puente de Lodge debe actualizarse para apuntar a ese ejecutable.

## Alcance de esta prueba

- El prototipo compila en Windows y está conectado al host Lodge para abrir Servo como proceso separado.
- La URL actual se transmite al abrir; la recarga se hace con F5.
- Conserva el motor experimental existente de Lodge.
- No comparte pestañas, historial, cookies, preferencias ni datos entre los motores.
- El contenido de Servo no está incrustado en la ventana Slint: usa su propia ventana y contexto gráfico.
- No hay aún medición de consumo de RAM ni comparación controlada con Chromium o con el motor actual.
- Servo tiene diferencias de compatibilidad web; que una página abra no significa que sitios complejos funcionen igual que en Chromium.

Esta integración es una prueba de viabilidad técnica, no un reemplazo listo para uso diario. La fase siguiente debería validar varios sitios representativos y medir memoria con un protocolo equivalente antes de decidir si se invierte en integrar pestañas, navegación y perfil dentro de Lodge.
