# Estilo visual de Quimera en el iPhone

> **Actualizado el 2026-12-22:** en el escritorio, «te necesita» se marca con caminos rojos y no con rojo pleno. Donde este archivo diga otra cosa, manda la sección de caminos de [SKILL.md](../SKILL.md).

Origen: esta parte la escribe la sesión del tráiler, que **no construyó la app**. La construyó otra (transcripción `fd3f0d2f…`, 2026-12-21). Los valores salen del código en commit; las citas de Jared, de esa transcripción. Los «porqué» sin cita son lectura del código, no palabras suyas.

Rutas relativas a `prototipo/iphone/Quimera/`:
`Dibujo/Tema.swift` (colores, curvas, botones) · `Dibujo/Figura.swift` (figura, cargador, logo) · `QuimeraApp.swift` (barra, transiciones) · `Pantallas/{Proyectos,TeNecesita,DetalleProyecto,Vincular,Ajustes}.swift` · `Datos/Modelos.swift` (estados). Avisos: `prototipo/fiber-rs/src/resumen_movil.rs`.

## 1. Principios, por importancia

1. **Un foco por pantalla.** Una cosa enorme y el resto claramente menor. Se entiende sin leer todo.
2. **El proyecto es su figura.** Polígono imposible con un lado por fase: identidad, avance y estado en un solo dibujo. Es lo que sacó a la app de lo genérico.
3. **El color significa estado.** Crema = hecho o acción principal; verde = trabajando; rojo = te necesita. No se usa de adorno.
4. **El rojo pleno se reserva.** Ocupa la pantalla solo si hay algo que decidir. Si aparece siempre, deja de avisar.
5. **Jerarquía por tamaño y espacio, no por cajas.** Las filas van directo sobre el fondo, sin tarjeta ni divisor. Panel solo para agrupar algo vivo (actividad, ajuste).
6. **Superficies planas.** Sin bordes, sombras, degradados, vidrio ni brillo.
7. **Lenguaje humano.** Qué pasó, qué falta y cuánto cuesta decidir. Sin códigos del motor.
8. **Lo que gasta o detiene se confirma**, y antes se dice la consecuencia.
9. **El movimiento explica un cambio.** Lo que no cambió queda quieto.

## 2. Valores exactos

### Colores (`Tema.swift`; solo tema oscuro)
| Nombre | Hex | Papel |
|---|---|---|
| fondo | `#12161f` | toda la pantalla |
| panel | `#1e2534` | tarjeta de actividad, botón secundario, botón volver |
| barra | `#293246` | barra flotante de secciones |
| apagado | `#343e54` | fase pendiente o descartada, línea sin recorrer |
| crema | `#f1ebec` | fase verificada, cifra grande, botón principal, selección |
| verde | `#a8b64f` | fase en curso, agente, «Conectada» |
| rojo | `#992f3d` | superficie de «te necesita» |
| rojoClaro | `#c04a57` | fase con problema sobre fondo oscuro, punto de aviso |
| rojoHondo | `#7a2430` | sobre rojo: riel del deslizador, fase pendiente |
| rojoTexto | `#eb8f9b` | texto de error, acción destructiva sobre panel |
| sobreRojo | `#f7dfe2` | texto secundario sobre rojo |
| tinta | `#171c26` | texto sobre crema; fase con problema sobre rojo |
| texto / texto2 / texto3 | `#e5e1e6` / `#b9b6c4` / `#a3a6b7` | principal / secundario / apoyo |

### Letra (SF del sistema; puntos)
| Uso | Tamaño y peso | Tracking |
|---|---|---|
| Número de comprobación (Vincular) | 104 bold, cifras de ancho fijo | +2 |
| Número dentro de la figura | 92 bold | −3 |
| Cronómetro | 52 bold, cifras de ancho fijo | −1.5 |
| Titular de Vincular | 48 bold | −1.4 |
| Titular de «te necesita» | 44 bold (cede hasta 60 %) | −1.2 |
| Nombre de la fase (detalle), equipo (Ajustes) | 40 bold | −1 |
| Nombre del proyecto destacado | 36 bold | −0.8 |
| Título de bloque rojo | `title3` bold | — |
| Explicación sobre rojo, «de N» | `title3` (N en medium) | — |
| Rótulo, botón, agente | `headline` | — |
| Nombre en fila / texto vivo | `body` semibold / medium | — |
| Detalle de fila, eventos, notas | `subheadline` | — |

Pocos pesos: bold para el foco, semibold o medium para nombres, regular para apoyo. Cuanto más grande, más cerrado el tracking.

### Espacios, radios y controles
- Margen lateral **24**; **28** en rojo y Vincular. Bajo el contenido, 118–120 para librar la barra.
- Radio **28** en paneles y bloques rojos. Botones y barra: cápsula. Botón volver: círculo de 46.
- Relleno: panel 22, bloque rojo 20. Filas: 11 vertical, 16 entre figura y texto.
- Entre bloques del detalle: 20–34; entre rótulo y titular: 4.
- `BotonLleno`: todo el ancho, alto mínimo **58**, `headline`. Principal: crema con tinta. Secundario: panel. Destructivo: panel con rojoTexto, no rojo lleno. Desactivado: opacidad 0.5.
- Barra: tres íconos de 66×52, separación 6; el elegido es una cápsula crema con ícono en tinta.
- Deslizador: riel de 72, botón crema de 60, margen 6; confirma al pasar el **88 %**.

### Figura (`Dibujo/Figura.swift`; misma geometría que `prototipo/src/lib/ui/orbe/figura.ts`)
- Un lado por fase, desde arriba y en sentido horario. Con 0 o 1 fase usa 6 lados; con 2, usa 4 (cada fase ocupa varios).
- Colores: crema verificada, verde en curso, rojoClaro con problema, apagado pendiente. Sobre rojo: tinta el problema y rojoHondo lo pendiente.
- Separación entre vigas: trazo **del color del fondo**, 1.6 % del ancho (mínimo 1). Hay que pasarle el fondo real.
- **Fina** (interior 0.634, arista 0.796): figuras grandes. Portada máx. 350, rojo máx. 210, vacío 180.
- **Gruesa** (interior 0.5, arista 0.72): pequeñas. Filas y cabecera 46, bloque rojo 52.
- Solo late la figura **grande** de un proyecto **trabajando**. Las pequeñas quedan quietas.

## 3. Cómo se arma cada pantalla

**Foco (Proyectos).** Logo 46 a la izquierda y «● equipo» a la derecha → figura grande con «4 / de 7» dentro → nombre 36 → una frase de estado, verde si trabaja («Codex. Ejecutando…»). Después, bloque rojo si alguien te necesita y luego las filas.

**Te necesita.** Fondo rojo de borde a borde. Figura 210 arriba a la izquierda → nombre del proyecto (chico) → qué pasó (44) → explicación → evidencia en crema («48 pruebas pasan», «23 archivos cambiados») → costo de la acción → deslizador abajo. Un pedido por página. Si no se resuelve desde ahí: «Esto se resuelve en la Mac.»

**Trabajando (detalle).** Rótulo verde «Fase 4, en curso» → nombre de la **fase** en 40 → panel con cronómetro y agente, qué hace ahora, «3 de 8 pasos del plan» y los **4** eventos más recientes → Pausar y Cancelar → línea de fases.

**Lista.** Figura gruesa 46 + nombre y estado en una línea cada uno + «2/5» a la derecha. Sin caja ni divisor. Los que te necesitan no se repiten aquí: van en el bloque rojo.

**Fases.** Línea vertical: rombo de 15 (cuadrado girado 45°, radio 2.5) y línea de 2, crema si la fase está verificada y apagada si no. La actual en semibold; las pendientes en texto3. Sin tarjetas por fase.

**Vacío.** Figura apagada de 180, título en `title2` bold y una frase que dice qué hacer o cuándo aparecerá algo.

**Carga.** `Cargador`: seis vigas rodando, crema y rojo (120 en pantalla, 64 en detalle, 40 en un botón). Es la única carga; no hay ruedita ni silueta.

## 4. Movimiento

| Qué | Duración y curva |
|---|---|
| Cambio de datos o de estado (`cambio`) | 0.38 s `smooth` |
| Selección en la barra (`seleccion`) | 0.32 s `snappy`, rebote 0.06; la cápsula se desliza |
| Figura al entrar (`armado`) | 1.0 s `smooth`; vigas una tras otra desde afuera |
| Fase que cambia de estado | 0.7 s; su viga se separa 7 % del radio, cambia de color y encaja |
| Viga en curso | latido de 2.4 s, separación máxima 6 % del radio |
| Textos y tarjetas (`Asomar`) | fundido + 14 pt al entrar, 7 al salir |
| Cambio de sección | sale en 0.12 s, entra en 0.28 s con espera de 0.1: los textos no se mezclan |
| Cifras | rueda solo la que cambia (cronómetro 0.45 s) |
| Al tocar | escala 0.975 (tarjeta, 0.2 s) o 0.97 (botón, 0.18 s) |
| Abrir detalle | crece desde la fila o figura tocada y vuelve a ella |
| Cargador | ciclo de 2.6 s; giro completo cada 18 s |

Quietos: fondo, filas, títulos, paneles y figuras pequeñas. La portada se arma una sola vez por proyecto. Con «Reducir movimiento» se apagan latido, armado, desplazamiento, cargador y cifras; quedan los fundidos.

## 5. Textos

- Voseo, frases cortas, sin exclamaciones ni tecnicismos.
- Estados: «Trabajando», «En pausa», «En espera», «Terminado», «Cancelado», «Te necesita». En vacío: «Nada te necesita».
- Fase: «Fase 4, en curso». Accesibilidad: verificada, en curso, te necesita, pendiente, descartada.
- Avisos: titular con el hecho y detalle con lo que sigue. «La revisión quedó incompleta» / «Los cambios están listos. Falta que el revisor termine de leerlos.»
- Acciones, un verbo: Continuar, Pausar, Cancelar, Volver a auditar. En el diálogo, el botón repite la acción y la salida es «Volver».
- El costo se dice antes: «Usa cuota de Claude. No cambia el código.» · «Autoriza un intento más y usa cuota del agente.»
- Singular y plural bien hechos: «1 prueba pasa», «48 pruebas pasan».

## 6. Qué dijo Jared y qué decidió la IA

**Jared, con sus palabras**
- Primeras pantallas, que eran listas de tarjetas iguales: «Que la app se vea más moderna / Se ve muy meh».
- Primeros logos, caricaturescos: «Seas mamon claude están horribles». Eligió el 2 (Q redonda en hexágono imposible).
- Pantallas rehechas con la figura por fases: «Perfecto luz verde».
- Figura: «Ese icono nos servirá como loader y para reemplazar los orbes / Es solo de hacer una animación interesante con la figura».
- Movimiento: «se le puede agregar animaciones smooth?».
- Escritorio: «no crees que la app de escritorio se ve muy antigua comparada a la del iphone?».
- Regla anterior, para toda Quimera: «ese borde que brilla no, quítalo y que sea una regla, se ve horrible».

**Decidió la IA y él aprobó en conjunto, sin comentar cada punto:** un lado por fase, rojo a pantalla completa, número dentro de la figura, deslizar para confirmar, barra de tres íconos, colores, tamaños y textos.

**Decidió la IA al construir:** duraciones y curvas, grosor de la figura según tamaño, 4 eventos recientes, y que «Cancelar» detenga solo la fase.

No encontré que pidiera corregir tamaños, colores ni textos de la versión instalada.

## 7. Qué llevar al escritorio

**Sirve igual:** papeles del color, figura y sus dos grosores, un foco por vista, filas sin caja, línea de rombos, tono, costo antes de la acción, radios amplios, botones llenos y reglas de movimiento.

**Hay que adaptar**
- **Foco:** en Fases, el proyecto o la fase elegida; la lista al lado y en menor peso.
- **Tamaños:** conservar la proporción (titular unas 2.5 veces el cuerpo), no los puntos.
- **Botones:** a su ancho natural, no de lado a lado; 58 de alto es medida de dedo.
- **Rojo:** en la vista que pide la decisión. Con varios pendientes, uno en grande y el resto en lista, no varias superficies rojas.
- **Muchas fases:** pasadas unas 10, los lados se confunden a 46 (estimación, no medida). Apoyarse en «n/N» y en la línea de fases.
- **Más detalle:** el escritorio sí puede mostrar plan, archivos, pruebas y registro, al abrir la fase y no todo a la vez.
- **Tema claro:** el iPhone no tiene. Los equivalentes hay que diseñarlos y medir su contraste.
- **Puntero y teclado:** el iPhone no define estados al pasar el puntero ni foco de teclado. Hacen falta, y sin brillo.
- **Curvas:** traducirlas al motor propio `prototipo/src/lib/ui/movimiento`; `smooth` y `snappy` son de SwiftUI.

**Solo del teléfono:** deslizar para confirmar (en escritorio, botón y confirmación), barra flotante, vibración, un pedido por página, jalar para actualizar, crecer a pantalla completa y Vincular con cámara.
