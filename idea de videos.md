# Ideas de videos — Castor (ORCHESTOR)

Ya hechos: el **video explicativo** (con voz) y el **spot de 30 s** en bucle para la segunda pantalla del stand.

Decisión: los videos 1 y 2 se hacen **cuando el proyecto esté terminado**, porque todavía no sabemos qué nos diferenciará al final ni cómo funcionará el producto acabado. El video 3 se puede hacer antes, porque lo que explica ya existe y está probado.

---

## 1. Cómo nos diferenciamos de la competencia

- **Objetivo:** que el jurado entienda en menos de un minuto por qué Castor no es "otro orquestador de agentes".
- **Mensaje central:** varias IAs trabajan en paralelo en tu máquina, y está **demostrado** que no pueden salirse de su carpeta ni tocar tus secretos. Además, el código se verifica con pruebas que ejecuta el motor; no nos fiamos de que la IA diga "listo".
- **Ideas:**
  - Comparativa visual: "otros orquestadores" (agentes con acceso total, sin verificación) frente a Castor (caja + pruebas + auditoría + humano al final).
  - Puntos clave: aislamiento verificado por el kernel, presupuesto de invocaciones, evidencia de cada ejecución, nada se integra sin revisión.
- **Pendiente:** definir la competencia real cuando el producto esté cerrado.

## 2. Cómo funciona todo por detrás (arquitectura)

- **Objetivo:** mostrar el recorrido completo de una orden.
- **Recorrido:**
  1. El usuario escribe una orden en el chat.
  2. Claude la divide en fases y asigna quién programa y quién escribe las pruebas.
  3. El motor valida el plan contra sus límites.
  4. Cada agente trabaja en su propio worktree, dentro de su sandbox.
  5. El motor ejecuta las pruebas, Claude audita y la fase queda VERIFICADA.
  6. La siguiente fase parte del resultado verificado de la anterior.
- **Ideas:** diagrama animado del flujo (chat → planificador → fases → agentes en cajas → pruebas → auditoría → candidato en su rama).
- **Pendiente:** esperar a que la arquitectura final esté estable.

## 3. Qué es un sandbox y qué son los canarios (nuevo)

- **Objetivo:** explicar de forma sencilla la idea de seguridad más importante de Castor. Sirve para el público general y para el jurado.
- **Guion propuesto:**
  1. **El problema.** Para que una IA programe sin pedir permiso a cada paso, hay que darle acceso total al ordenador. Si se equivoca, o lee instrucciones maliciosas (prompt injection), podría leer tus contraseñas, borrar archivos o enviar datos fuera.
  2. **El sandbox (la caja de arena).** Como un arenero en el parque: dentro el niño juega y construye lo que quiera, pero no puede salir a la calle. Cada agente de Castor:
     - solo puede escribir en su propia carpeta;
     - no puede leer secretos (`.ssh`, credenciales) ni el código de otros agentes;
     - solo puede conectarse por HTTPS.
     Lo impide **el sistema operativo**, no la buena voluntad de la IA.
  3. **Los canarios.** Los mineros llevaban un canario a la mina: si el pájaro se desmayaba, había gas y salían a tiempo. Antes de cada ejecución, Castor mete un pequeño programa de prueba en la caja, que intenta escribir fuera, leer secretos y abrir puertos prohibidos. Todo debe dar "bloqueado" (`EPERM`). Si algo no coincide, **el agente no arranca** y no se gasta ni una invocación.
  4. **La historia real (opcional, muy potente).** Durante la prueba real F8 descubrimos que Codex no podía funcionar dentro de la caja. Cada intento avanzó un paso: login, plan, arranque, red. Cada vez abrimos solo lo mínimo, con evidencia del kernel de macOS. Mensaje: *"se empieza cerrando todo y se abre solo lo justo"*.
  5. **El cierre honesto.** El sandbox es una capa, no toda la seguridad. Castor la combina con pruebas ejecutadas por el motor, auditoría independiente y revisión humana antes de integrar.
- **Ideas visuales:**
  - Agentes como figuras dentro de cajas de cristal; los intentos de salir rebotan con un "EPERM".
  - El canario en su jaula, iluminándose en verde con cada comprobación superada antes de que entre el agente.
  - Tabla animada del canario: escribir en su carpeta ✅, en tu carpeta 🚫, leer secretos 🚫, red no permitida 🚫.
  - Contador de invocaciones que no se mueve cuando el canario detiene la ejecución.
- **Formato sugerido:** 60–90 s, con el mismo estilo visual que el video explicativo (paleta y fondo de panal). Puede llevar voz o ir sin voz con textos en pantalla, según la pantalla del stand.
