# Fluidez del escritorio

## Qué estaba mal

- El efecto genio generaba 17 cuadros con un polígono de 26 puntos sobre cada ventana viva. En WKWebView eso obliga a repintar contenido durante el vuelo; no se midieron milisegundos ni cuadros perdidos.
- La inversión rápida de minimizar/restaurar abandonaba la espera de la animación y podía dejar el estado visual desfasado. La apertura sumaba un rebote al movimiento de la barra.
- La lupa medía cada botón y escribía estilos en cada evento de puntero. Al soltar un redimensionado antes del siguiente cuadro podía guardarse el tamaño anterior.
- El recorrido animaba posición y dimensiones del foco, propiedades que requieren layout y pintura.

## Qué cambió

- Minimizar y restaurar duran 360 ms y usan solo escala, traslación y opacidad; la desaparición ocurre al final. La animación arranca tras dos cuadros de pintura para que el gesto sea visible. El destino es el centro del botón, limitado a la parte visible de la barra si hubo scroll. El cálculo parte del rectángulo real, incluso con ventana maximizada o escritorio desplazado.
- La animación se invierte al interrumpirla y solo el gesto vigente puede ocultar o limpiar la ventana. Se retiran sombra, desenfoque y `will-change` únicamente durante vuelo o arrastre; la ventana minimizada queda inerte para foco y teclado.
- La apertura dura 220 ms sin rebote. La lupa mide al entrar o cambiar la geometría y actualiza como máximo una vez por cuadro, sin transición que persiga al puntero. Mover y redimensionar también actualizan una vez por cuadro; al soltar se guarda el resultado final.
- El foco del recorrido cambia de geometría sin transición. Se mantienen las superficies de cristal visibles cuando no hay un gesto.

## Queda

- Verificar la sensación y los cuadros reales en WKWebView sobre macOS 14 Intel Retina con imagen y GIF. Los tests y el chequeo estático no miden GPU ni repintados.
- El sondeo de tareas cada 5 segundos sigue activo por su función de sincronización. Los intervalos de ASCII y navegador ya se detienen cuando no corresponde; el temporizador de concentración continúa minimizado porque así lo promete la interfaz.
