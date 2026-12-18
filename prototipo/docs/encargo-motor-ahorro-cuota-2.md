Sí: implementa la tarea descrita en este encargo, fase por fase.

# Encargo: continuación del ahorro de cuota (fases 9 y 10)

Sigue a `encargo-motor-ahorro-cuota.md`; valen sus reglas y la anti-regresión: los conteos de bun, svelte-check, fiber-rs (`--no-fail-fast`) y src-tauri no bajan.

## Fase 9: el relevo no se pierde con cortes seguidos

**Fallo:** `relevo_fase::preparar_sesion` borra `.quimera/estado.md` al abrir cada sesión y `Relevo::capturar` reemplaza las notas por lo que encuentre. Si la sesión B se corta antes de escribir, las notas de A desaparecen y la sesión C no las recibe. Pasa al agotarse dos cuentas seguidas.

1. Si una sesión no dejó notas válidas (ausentes, vacías, enormes o rotas), se conservan las últimas válidas, dentro del mismo intento y entre intentos. Unas notas nuevas válidas sí reemplazan a las anteriores.
2. Las notas heredadas se marcan como de una sesión anterior, para que el agente sepa que los archivos pueden haber cambiado después. Archivos, fallo y hallazgos siempre son los más recientes.
3. Guarda las notas heredadas en la copia del intento **antes** de lanzar al agente, para que sobrevivan si Quimera se cierra.
4. «Empezar de cero» y `relevo_descartado` siguen descartándolo todo: las notas no reaparecen desde un intento más viejo.
5. Recupera en la consigna la indicación que se perdió en la Fase 5: «Continúa desde ahí sin reescribir lo que ya sirve».

**Pruebas:** A escribe, B se corta por cuota sin escribir, C recibe las notas de A; lo mismo entre intentos y con reparaciones; B deja un archivo roto; B escribe y reemplaza; cierre de Quimera durante B; empezar de cero tras B.

## Fase 10: chat nuevo cuando la conversación crece

**Por qué:** en cada paso se relee toda la conversación (96,5 % de la entrada medida). Codex solo informa el total al terminar (`turn.completed`), así que el motor lo **estima** con los eventos que ya recibe. No hace falta una medida exacta para decidir cuándo conviene un chat nuevo.

1. **Estimación:** función pura que acumula, por sesión, la consigna más los `item.completed` de `codex exec --json` (mensajes, comandos, salidas y lo demás que entra al contexto), a 4 bytes por token. Cada salida cuenta como máximo `LIMITE_TOKENS_SALIDA_CODEX`. Se calcula con el evento original, antes del recorte del registro de actividad, y sin contar dos veces `item.updated` e `item.completed`.
2. **Segunda señal:** cantidad de llamadas a herramientas. El corte se pide con ~100.000 tokens estimados, o con ~50.000 y muchas llamadas (propuesta: 60). Constantes con nombre, en un solo lugar.
3. **Cierre cooperativo, sin matar el proceso:** al pasar el umbral, el motor crea la señal `.quimera/cerrar-sesion`. La consigna dice: «Al terminar cada paso, después de actualizar `avance.json` y `estado.md`, revisa si existe `.quimera/cerrar-sesion`. Si existe y quedan pasos, termina tu turno ahí: otra sesión continuará». Nunca se corta a mitad de un paso. Si el agente ignora la señal, todo sigue como hoy. La señal se borra al abrir cada sesión.
4. **Continuación:** si la sesión terminó bien, había señal, quedan pasos y hay notas válidas, el motor abre otra sesión en el mismo worktree, con el mismo agente, cuenta y alcance, y con el relevo. Va **antes** de pruebas y auditoría, que corren una vez al final sobre todo el trabajo.
5. **Sin bucles:** máximo 6 sesiones por ciclo. Cada una debe terminar al menos un paso nuevo; si no, se pasa a pruebas como hoy. Cancelar, pausar, horario y cuota se respetan también entre sesiones.
6. **Cuentas claras:** no cuenta como intento ni reparación. Cada sesión deja su recibo de uso. Si el presupuesto de invocaciones no alcanza para abrir otra y además auditar, no se abre. El tope de invocaciones del operador se sigue respetando.
7. **Solo Codex** e implementación con `pasos` en el plan. Sin pasos, con Claude o Antigravity, y en reparaciones, igual que hoy.
8. **Visible:** un paso en la actividad, «Siguió en un chat nuevo para gastar menos», con el tamaño estimado. Para Jared sigue siendo una sola fase.
9. **Calibración:** guarda junto al recibo la estimación, las llamadas y el total real, para ajustar los umbrales. No los ajustes automáticamente.
10. **Apagable:** interruptor en Ajustes · Agentes, «Abrir un chat nuevo cuando la conversación crece», encendido por defecto, con los componentes existentes.

**Pruebas (ejecutor falso, sin agentes reales):** estimación con salidas enormes y sin doble conteo; señal y continuación; agente que ignora la señal; sesión sin avance; máximo de sesiones; presupuesto justo; cuota agotada en la segunda sesión; cancelación entre sesiones; pruebas y auditoría una sola vez; plan sin pasos; interruptor apagado.
