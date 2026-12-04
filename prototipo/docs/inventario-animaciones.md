# Inventario de animaciones de Quimera

Las referencias corresponden al código anterior al retiro. Cada fila contabiliza un efecto, un ajuste de movimiento o un mecanismo de seguimiento. Las definiciones de fotogramas se documentan aparte del recuento para evitar duplicar sus usos.

Los valores de los tokens eran 150 ms para `--t-rapido`, 200 ms para `--t-medio`, 240 ms para `--t-acordeon` y 200 ms para `--t-cajon`. La curva `--e-out` era `cubic-bezier(.333333, 1, .666667, 1)`. Cuando una transición omite la curva, se aplica `ease`.

| Zona | Retiradas | Conservadas |
| --- | ---: | ---: |
| Ajustes | 7 | 0 |
| Asistente | 12 | 3 |
| Automatizaciones | 2 | 0 |
| Biblioteca y habilidades | 70 | 0 |
| Chat | 4 | 2 |
| Controles compartidos | 25 | 9 |
| Cuotas | 2 | 0 |
| Diagnóstico | 0 | 1 |
| Diseño | 10 | 1 |
| Escritorio y ventanas | 31 | 7 |
| Escucha | 10 | 0 |
| Fases y objetivos | 16 | 1 |
| Inspector | 3 | 0 |
| Launchpad | 6 | 0 |
| Móvil | 26 | 1 |
| Navegador | 2 | 1 |
| Notas | 5 | 0 |
| Notificaciones | 2 | 0 |
| Permisos | 1 | 0 |
| Propuestas | 1 | 0 |
| Proyectos | 16 | 0 |
| Reuniones | 4 | 0 |
| Tablero | 1 | 0 |
| Terminal | 0 | 1 |
| Trabajos | 16 | 0 |
| Trazas | 2 | 2 |
| **Total** | **274** | **29** |

## Ajustes

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/ajustes/PanelConsumo.svelte:91 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/ajustes/Correo.svelte:31 | p class="error" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/ajustes/Correo.svelte:34 | p class="error" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/ajustes/AvisoCorreo.svelte:18 | aside | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/ajustes/Ajustes.svelte:44 | div class="ajustes" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/ajustes/Ajustes.svelte:46 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/estado/tema.svelte.ts:42 | Cambio de tema (View Transition) | Opacidad · 200 ms (--t-medio) · --e-out | element.animate | no: el color ya indica el cambio |

## Asistente

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/asistente/TextoRespuesta.svelte:16 | .animar span | animation: palabra 280ms var(--e-out) var(--demora) both · opacidad, desenfoque y desplazamiento | Animación CSS | no: el cambio de estado basta |
| src/lib/modulos/asistente/TextoRespuesta.svelte:17 | @keyframes palabra | opacity, filter, transform · duración y curva en la regla que lo aplica | Definición @keyframes | no: efecto ornamental |
| src/lib/modulos/asistente/Asistente.svelte:153 | div class="asistente" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/asistente/OrbeEntrada.svelte:61 | Orbe de partículas en canvas | Posición, giro y brillo · continuo · delta por cuadro | requestAnimationFrame | no: la carga ya tiene un indicador |
| src/lib/modulos/asistente/OrbeEntrada.svelte:228 | .forma::before | animation: mo-spin 7s linear infinite · ángulo del degradado | Animación CSS | no: el cambio de estado basta |
| src/lib/modulos/asistente/OrbeEntrada.svelte:229 | .forma::after | animation: mo-drift 5s var(--e-out) infinite alternate · desplazamiento horizontal | Animación CSS | no: el cambio de estado basta |
| src/lib/modulos/asistente/OrbeEntrada.svelte:246 | .puntos i | animation: mo-dot 1.2s linear infinite · opacidad | Animación CSS | conservada: indica actividad en curso |
| src/lib/modulos/asistente/OrbeEntrada.svelte:247 | .puntos i:nth-child(2) | animation-delay: 150ms | Animación CSS | conservada: indica actividad en curso |
| src/lib/modulos/asistente/OrbeEntrada.svelte:247 | .puntos i:nth-child(3) | animation-delay: 300ms | Animación CSS | conservada: indica actividad en curso |
| src/lib/modulos/asistente/OrbeEntrada.svelte:249 | .sacudida | animation: mo-shake 240ms var(--e-out) both · opacidad y desplazamiento horizontal | Animación CSS | no: el cambio de estado basta |
| src/lib/modulos/asistente/OrbeEntrada.svelte:251 | @keyframes mo-spin | --quimera-orbe-angle · duración y curva en la regla que lo aplica | Definición @keyframes | no: efecto ornamental |
| src/lib/modulos/asistente/OrbeEntrada.svelte:252 | @keyframes mo-drift | transform · duración y curva en la regla que lo aplica | Definición @keyframes | no: efecto ornamental |
| src/lib/modulos/asistente/OrbeEntrada.svelte:253 | @keyframes mo-dot | opacity · duración y curva en la regla que lo aplica | Definición @keyframes | conservada: fotogramas del indicador en curso |
| src/lib/modulos/asistente/OrbeEntrada.svelte:254 | @keyframes mo-shake | transform, opacity · duración y curva en la regla que lo aplica | Definición @keyframes | no: efecto ornamental |
| src/lib/modulos/asistente/orbeTiempo.ts:61 | Barra, orbe y respuesta | Opacidad, anchura, escala y parámetros del orbe · tramos de hasta 920 ms · curvas Bézier out, io, vortex y card | requestAnimationFrame | no: demora el acceso a la respuesta |
| src/lib/modulos/asistente/EntradaAsistente.svelte:77 | .resplandor | transition: opacity 160ms ease-out | Transición CSS | no: el cambio de estado basta |
| src/lib/modulos/asistente/coordinador/EditorPlan.svelte:40 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/asistente/coordinador/EditorPlan.svelte:42 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/asistente/coordinador/Coordinador.svelte:193 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/asistente/coordinador/Coordinador.svelte:206 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |

## Automatizaciones

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/automatizaciones/Automatizaciones.svelte:59 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/automatizaciones/Automatizaciones.svelte:98 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |

## Biblioteca y habilidades

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/skills/DetalleEmpresa.svelte:100 | aside class="detalle-empresa tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/skills/DetalleEmpresa.svelte:137 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/DetalleEmpresa.svelte:208 | p class="ayuda mal" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ModalAprobacionReforzada.svelte:122 | dialog class="modal-reforzado modal-biblioteca tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/skills/ModalAprobacionReforzada.svelte:278 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ExploradorGithub.svelte:76 | section class="github" | Opacidad · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ExploradorGithub.svelte:98 | div class="banda aviso" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/skills/ExploradorGithub.svelte:108 | div class="banda aviso" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/skills/ExploradorGithub.svelte:159 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ExploradorGithub.svelte:173 | div class="vacio tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ExploradorGithub.svelte:206 | div class="vacio tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/EmpresasBiblioteca.svelte:191 | section class="empresas" | Opacidad · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/EmpresasBiblioteca.svelte:251 | div class="vacio tarjeta vacio-alerta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/EmpresasBiblioteca.svelte:261 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/EmpresasBiblioteca.svelte:274 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/EmpresasBiblioteca.svelte:306 | div class="vacio tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/EmpresasBiblioteca.svelte:313 | div class="vacio tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/RankingsBiblioteca.svelte:154 | section class="rankings" | Opacidad · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/RankingsBiblioteca.svelte:223 | div class="vacio tarjeta vacio-alerta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/RankingsBiblioteca.svelte:233 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/RankingsBiblioteca.svelte:246 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/RankingsBiblioteca.svelte:277 | div class="vacio tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/InstaladosBiblioteca.svelte:153 | section class="instalados" | Opacidad · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/InstaladosBiblioteca.svelte:155 | div class="vacio tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/InstaladosBiblioteca.svelte:220 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/InstaladosBiblioteca.svelte:231 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/InstaladosBiblioteca.svelte:246 | div class="vacio tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/InstaladosBiblioteca.svelte:261 | div class="vacio tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/InstaladosBiblioteca.svelte:317 | span class="grupo-confirmar" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/biblioteca.css:259 | .panel-skills details > summary.con-flecha::before | transition: transform var(--t-rapido) var(--e-out) | Transición CSS | no: el cambio de estado basta |
| src/lib/modulos/skills/Skills.svelte:259 | section class="panel-skills" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/Skills.svelte:272 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/Skills.svelte:280 | div class="banda exito" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ReforzadosBiblioteca.svelte:139 | section class="reforzados" | Opacidad · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ReforzadosBiblioteca.svelte:141 | div class="vacio tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ReforzadosBiblioteca.svelte:216 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ReforzadosBiblioteca.svelte:224 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ReforzadosBiblioteca.svelte:234 | div class="vacio tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ReforzadosBiblioteca.svelte:247 | div class="vacio tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ReforzadosBiblioteca.svelte:309 | span class="grupo-confirmar" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/DetalleElemento.svelte:111 | aside class="detalle tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/skills/DetalleElemento.svelte:137 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/DetalleElemento.svelte:264 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/DetalleElemento.svelte:304 | p class="ayuda mal" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/DetalleInstalado.svelte:65 | aside class="detalle-instalado tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/skills/DetalleInstalado.svelte:91 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/DetalleInstalado.svelte:154 | span class="grupo-confirmar" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ModalActivarReforzado.svelte:103 | dialog class="modal-activar modal-biblioteca tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/skills/ModalActivarReforzado.svelte:141 | section class="paso-bloque" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ModalActivarReforzado.svelte:156 | section class="paso-bloque segunda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ModalActivarReforzado.svelte:186 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/BannerFuenteRankings.svelte:69 | div class="banda aviso" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/skills/BannerFuenteRankings.svelte:85 | div class="banda aviso" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/skills/DetalleReforzado.svelte:69 | aside class="detalle-reforzado tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/skills/DetalleReforzado.svelte:97 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/DetalleReforzado.svelte:147 | span class="grupo-confirmar" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ModalAprobacionInstalacion.svelte:116 | dialog class="modal-aprobacion modal-biblioteca tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/skills/ModalAprobacionInstalacion.svelte:154 | div class="banda exito" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/ModalAprobacionInstalacion.svelte:290 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/CatalogoBiblioteca.svelte:176 | section class="catalogo" | Opacidad · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/CatalogoBiblioteca.svelte:198 | div class="banda aviso" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/skills/CatalogoBiblioteca.svelte:275 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/CatalogoBiblioteca.svelte:287 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/CatalogoBiblioteca.svelte:318 | div class="vacio tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/UsoAgentesBiblioteca.svelte:122 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/UsoAgentesBiblioteca.svelte:135 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/skills/UsoAgentesBiblioteca.svelte:160 | div class="banda aviso" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/skills/UsoAgentesBiblioteca.svelte:236 | .barra-ctx-fill | transition: transform var(--t-medio) var(--e-out) | Transición CSS | no: el cambio de estado basta |
| src/lib/modulos/quimera/Quimera.svelte:38 | section class="biblioteca vista-escritorio" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/quimera/Quimera.svelte:64 | div class="registro" | Opacidad, desplazamiento vertical y escala · 200 ms (0 ms si supera ocho filas) · cubicOut | Directiva Svelte transition:suave | no: el cambio visible ya da la señal |

## Chat

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/chat/ContextoChat.svelte:9 | section class="tarjeta contexto-panel" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/chat/ContextoChat.svelte:77 | div class="ctx-errores" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/chat/ChatTarea.svelte:17 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/chat/ListaMensajes.svelte:32 | Lista de mensajes | Scroll al final · un cuadro · sin curva | Scroll / requestAnimationFrame | conservada: mantiene a la vista el último mensaje |
| src/lib/modulos/chat/CompositorChat.svelte:36 | Compositor | Devuelve el foco al campo · un cuadro · sin curva | requestAnimationFrame | conservada: restituye el foco después del render |
| src/lib/modulos/chat/TarjetaPlan.svelte:160 | p class="error-plan" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |

## Controles compartidos

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/app.css:443 | Botones y resúmenes | Escala .98 al pulsar y desplazamiento −1 px al pasar el puntero | Estados CSS | no: el estado del control ya se distingue |
| src/app.css:376 | .btn | transition: transform var(--t-rapido) var(--e-out) | Transición CSS | no: el cambio de estado basta |
| src/app.css:384 | .btn:active:not(:disabled) | transform: scale(.97) | Estado CSS | no: el estado es visible de inmediato |
| src/app.css:416 | @keyframes gira | transform · duración y curva en la regla que lo aplica | Definición @keyframes | conservada: fotogramas del indicador en curso |
| src/app.css:421 | .gira | animation: gira 1s linear infinite · rotación | Animación CSS | conservada: indica actividad en curso |
| src/app.css:429 | *, *::before, *::after | transition-duration: 0.01ms !important | Transición CSS | no: el cambio de estado basta |
| src/app.css:446 | :root:root :is(button,summary):not(.ventana-arrastre,.ventana-tamano,[data-panda-acceso],[data-superficie-cierre],.fuera,.fondo,.modal-fondo,.modal-telon,.hoja-fondo,.velo,.scrim):not(:where(.terminal-panel .pantalla, .internet .pagina) *) | transition: transform var(--t-rapido) var(--e-out),translate var(--t-rapido) var(--e-out),scale var(--t-rapido) var(--e-out),opacity var(--t-rapido) var(--e-out) | Transición CSS | no: el cambio de estado basta |
| src/lib/layout/ModalCrearProyecto.svelte:61 | div class="modal-caja" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/layout/NuevaTarea.svelte:143 | div class="velo" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/layout/NuevaTarea.svelte:144 | div class="dialogo" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/ui/accesibilidad.css:21 | html[data-oculta] *, html[data-oculta] *::before, html[data-oculta] *::after | animation-play-state: paused !important | Ajuste de indicador | conservada: pausa los indicadores si la app está oculta |
| src/lib/ui/Grabador.svelte:61 | Barras de frecuencia | Altura según muestras del micrófono · por cuadro · sin curva | requestAnimationFrame | sí: confirma la entrada de audio |
| src/lib/ui/Grabador.svelte:204 | .rec-btn | transition: transform 0.15s | Transición CSS | no: el cambio de estado basta |
| src/lib/ui/Grabador.svelte:206 | .rec-btn:active | transform: scale(0.96) | Estado CSS | no: el estado es visible de inmediato |
| src/lib/ui/Grabador.svelte:218 | .rec-btn.on::after | animation: pulso-rec 1.4s ease-out infinite · opacidad y escala | Animación CSS | conservada: indica que el micrófono está grabando |
| src/lib/ui/Grabador.svelte:221 | @keyframes pulso-rec | opacity, transform · duración y curva en la regla que lo aplica | Definición @keyframes | conservada: fotogramas del indicador en curso |
| src/lib/ui/transicion.ts:76 | Contenido de details | Opacidad · 150 ms (--t-rapido) · --e-out | element.animate | sí: señala la expansión |
| src/lib/ui/Actualizacion.svelte:87 | aside class="actualizador actualizador-disponible" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/ui/Actualizacion.svelte:143 | aside class="actualizador actualizador-error" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/ui/Actualizacion.svelte:184 | .actualizador | transition: opacity var(--t-medio) var(--e-out) | Transición CSS | no: el cambio de estado basta |
| src/lib/ui/Actualizacion.svelte:340 | :global(.icono-pulso) | animation: pulso 1.5s ease-in-out infinite · opacidad | Animación CSS | conservada: indica actividad en curso |
| src/lib/ui/Actualizacion.svelte:360 | @keyframes pulso | opacity · duración y curva en la regla que lo aplica | Definición @keyframes | conservada: fotogramas del indicador en curso |
| src/lib/ui/vistaEscritorio.css:61 | .vista-escritorio :is(.control-vista, .fila-vista) | transition: background-color var(--t-rapido) var(--e-out), color var(--t-rapido) var(--e-out) | Transición CSS | no: el estado es visible de inmediato |
| src/lib/ui/vistaEscritorio.css:64 | :root:root .vista-escritorio button:is(.control-vista,.fila-vista) | transition: background-color var(--t-rapido) var(--e-out), color var(--t-rapido) var(--e-out) | Transición CSS | no: el estado es visible de inmediato |
| src/lib/ui/base.css:17 | .b | transition: transform var(--t-rapido) var(--e-out) | Transición CSS | no: el cambio de estado basta |
| src/lib/ui/base.css:21 | .b:active:not(:disabled) | transform: translateY(0) scale(.97) | Estado CSS | no: el estado es visible de inmediato |
| src/lib/ui/base.css:21 | .b:active:not(:disabled) | transition-duration: .06s | Transición CSS | no: el cambio de estado basta |
| src/lib/ui/base.css:36 | .b.fantasma:hover:not(:disabled) | transform: none | Estado CSS | no: el estado es visible de inmediato |
| src/lib/ui/base.css:115 | .esqueleto i | animation: brillo 1.4s ease-in-out infinite · opacidad | Animación CSS | conservada: indica actividad en curso |
| src/lib/ui/base.css:118 | @keyframes brillo | opacity · duración y curva en la regla que lo aplica | Definición @keyframes | conservada: fotogramas del indicador en curso |
| src/lib/ui/base.css:149 | button:is(.btn-pri, .btn-sec, .btn-principal, .btn-secundario):is(.btn-pri, .btn-sec, .btn-principal, .btn-secundario) | transition: transform var(--t-rapido) var(--e-out) | Transición CSS | no: el cambio de estado basta |
| src/lib/ui/base.css:159 | button:is(.btn-pri, .btn-sec, .btn-principal, .btn-secundario):is(.btn-pri, .btn-sec, .btn-principal, .btn-secundario):active:not(:disabled) | transform: scale(.97) | Estado CSS | no: el estado es visible de inmediato |
| src/lib/ui/botones/BotonNuevo.svelte:19 | .boton-nuevo | transition: background .14s ease,border-color .14s ease,transform .14s ease,box-shadow .14s ease | Transición CSS | no: el estado es visible de inmediato |
| src/lib/ui/botones/BotonNuevo.svelte:20 | .boton-nuevo:active:not(:disabled) | transform: translateY(1px) | Estado CSS | no: el estado es visible de inmediato |
| src/lib/ui/botones/BotonNuevo.svelte:25 | .rueda | animation: gira .7s linear infinite · rotación | Animación CSS | conservada: indica actividad en curso |
| src/lib/ui/botones/BotonNuevo.svelte:25 | @keyframes gira | transform · duración y curva en la regla que lo aplica | Definición @keyframes | conservada: fotogramas del indicador en curso |
| src/app.css:425 y src/lib/ui/accesibilidad.css:9 | Indicadores de actividad | Desactivación del movimiento por preferencia del sistema o de Quimera | Ajuste de indicador | conservada: respeta el movimiento reducido |
| src/lib/estado/accesibilidad.svelte.ts:33 | Ajuste de movimiento reducido | Cancela los indicadores en curso al cambiar la preferencia | Ajuste de indicador | conservada: responde sin reiniciar |
| src/lib/ui/Grabador.svelte:56 | Medidor de micrófono | Alturas medidas cada 250 ms tras el cambio; sin interpolación | Lectura de audio | conservada: confirma que entra audio durante la grabación |

## Cuotas

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/cuotas/PanelCuotas.svelte:30 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/cuotas/CuotaCuenta.svelte:46 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |

## Diagnóstico

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/diagnostico/servicio.ts:21 | Diagnóstico de rendimiento | Mide latencia de cuadros · sin cambios visuales | requestAnimationFrame | conservada: mide el rendimiento |

## Diseño

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/design/HistoryPanel.svelte:32 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/design/HistoryPanel.svelte:69 | div | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/design/BrowserHub.svelte:396 | [role="switch"] > span | transition: transform 0.15s | Transición CSS | no: el cambio de estado basta |
| src/lib/modulos/design/design-mode.css:194 | .design-workspace .status-dot.loading | animation: browser-pulse 1s ease-in-out infinite alternate · opacidad | Animación CSS | conservada: indica actividad en curso |
| src/lib/modulos/design/design-mode.css:340 | @keyframes browser-pulse | opacity · duración y curva en la regla que lo aplica | Definición @keyframes | conservada: fotogramas del indicador en curso |
| src/lib/modulos/design/ScreenshotEditor.svelte:111 | div class="scrim" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/design/ScreenshotEditor.svelte:112 | div class="editor" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/design/CaptureGallery.svelte:50 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/design/CaptureGallery.svelte:54 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/design/InspectorDiseno.svelte:257 | div | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/design/DesignMode.svelte:587 | p class="error" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/design/VisualStyles.svelte:164 | p class="visual-error" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |

## Escritorio y ventanas

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/App.svelte:111 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/fondo-video/ReproductorFondoVideo.svelte:39 | Fondo de video elegido por el usuario | Espera el primer cuadro del medio; reproducción nativa | requestAnimationFrame | conservada: muestra el medio cuando está listo |
| src/lib/modulos/fondo-video/ReproductorFondoVideo.svelte:60 | video | transition: opacity .15s ease | Transición CSS | no: el cambio de estado basta |
| src/lib/modulos/escritorio/FlotanteBarra.svelte:35 | .flotante-barra | transition: transform var(--t-acordeon) var(--e-out),opacity var(--t-acordeon) var(--e-out) | Transición CSS | no: el cambio de estado basta |
| src/lib/shell/VentanaEscritorio.svelte:124 | Ventana arrastrada o redimensionada | Posición y tamaño según el puntero · por cuadro · sin curva | Gesto / requestAnimationFrame | conservada: mantiene el agarre y el seguimiento |
| src/lib/shell/VentanaEscritorio.svelte:222 | .ventana-escritorio | transition: transform var(--t-medio) var(--e-out),opacity var(--t-medio) var(--e-out) | Transición CSS | no: el cambio de estado basta |
| src/lib/shell/VentanaEscritorio.svelte:227 | Marco de ventana | Opacidad y transformación inicial · 200 ms · --e-out | Transición CSS (@starting-style) | sí: señala la apertura |
| src/lib/shell/VentanaEscritorio.svelte:252 | .ventana-controles button | transition: transform var(--t-rapido) var(--e-out),opacity var(--t-rapido) var(--e-out) | Transición CSS | no: el cambio de estado basta |
| src/lib/shell/Recorrido.svelte:56 | div class="capa" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/shell/Recorrido.svelte:62 | div class="tarjeta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/shell/Recorrido.svelte:65 | div class="contenido" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/shell/PanelDiferido.svelte:22 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/shell/Paleta.svelte:72 | Resultados de la paleta | Scroll al resultado seleccionado · inmediato | Scroll | conservada: mantiene visible la selección con teclado |
| src/lib/shell/Paleta.svelte:100 | div class="fondo" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/shell/Paleta.svelte:101 | div class="paleta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/shell/Ventana.svelte:23 | Distribución de la ventana | Medición después de cambios de tamaño · un cuadro · sin curva | requestAnimationFrame | conservada: mide el tamaño del panel |
| src/lib/shell/Ventana.svelte:41 | p class="aviso-ventanas" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/shell/DisenoVentana.svelte:23 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/shell/Arbol.svelte:114 | div | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave | no: el cambio visible ya da la señal |
| src/lib/shell/ContenidoVentana.svelte:40 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/shell/ContenidoVentana.svelte:43 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/shell/ContenidoVentana.svelte:45 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/shell/ContenidoVentana.svelte:48 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/shell/ContenidoVentana.svelte:50 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/shell/ContenidoVentana.svelte:52 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/shell/UsoIa.svelte:36 | div class="detalle" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/shell/MenuTarea.svelte:78 | div class="menu-tarea" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/shell/IconoEstado.svelte:8 | :global(svg.estado.trabajando) | animation: gira 1.1s linear infinite · rotación | Animación CSS | conservada: indica actividad en curso |
| src/lib/shell/BarraEscritorio.svelte:93 | div class="menu-paneles" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/shell/BarraEscritorio.svelte:107 | button class="abierta" | Opacidad, desplazamiento vertical y escala · 200 ms (0 ms si supera ocho filas) · cubicOut | Directiva Svelte transition:suave | no: el cambio visible ya da la señal |
| src/lib/shell/BarraEscritorio.svelte:111 | button class="abierta" | Opacidad, desplazamiento vertical y escala · 200 ms (0 ms si supera ocho filas) · cubicOut | Directiva Svelte transition:suave | no: el cambio visible ya da la señal |
| src/lib/shell/BarraEscritorio.svelte:164 | button | transition: transform var(--t-rapido) var(--e-out),opacity var(--t-rapido) var(--e-out) | Transición CSS | no: el cambio de estado basta |
| src/lib/shell/BarraEscritorio.svelte:168 | .chevron | transition: transform var(--t-rapido) var(--e-out) | Transición CSS | no: el cambio de estado basta |
| src/lib/shell/Actividad.svelte:19 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/shell/TarjetaAprobacion.svelte:22 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/shell/movimiento.ts:5 | Montaje de contenido de ventanas | Dos cuadros para pintar el marco antes de montar; sin interpolación | requestAnimationFrame | conservada: permite cancelar el montaje y evita bloquear el primer render |
| src/App.svelte:102 | Arranque de escritorio | Dos cuadros para reactivar las transiciones CSS | requestAnimationFrame | no: solo habilitaba animaciones al montar |
| src/lib/shell/IconoEstado.svelte:8 y src/lib/shell/VentanaEscritorio.svelte:243 | Indicador de tarea en curso | Supresión del giro con movimiento reducido y en la cabecera de la ventana | Ajuste de indicador | conservada: el estado sigue visible sin giro en esos casos |

## Escucha

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/escucha/ModalAuditoria.svelte:12 | div class="modal-fondo" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/escucha/Escucha.svelte:441 | div class="escucha-ambito" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/escucha/Escucha.svelte:473 | div class="alerta exito" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/escucha/Escucha.svelte:481 | div class="alerta error" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/escucha/ModalSeguimiento.svelte:18 | div class="modal-fondo" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/escucha/ModalNuevoReporte.svelte:26 | div class="modal-fondo" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/escucha-publico/ConsultaSeguimiento.svelte:71 | div class="alerta-error" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/escucha-publico/escucha-publico.css:326 | .portal-escucha .btn-principal | transition: opacity var(--t-rapido) var(--e-out) | Transición CSS | no: el cambio de estado basta |
| src/lib/modulos/escucha-publico/EscuchaPublico.svelte:349 | section class="tarjeta comprobante-exito" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/escucha-publico/EscuchaPublico.svelte:405 | div class="alerta-error" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |

## Fases y objetivos

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/persistente/SelectorCuentaAgente.svelte:57 | p class="error" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/persistente/SelectorRoles.svelte:200 | span class="rol-error" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/persistente/TrabajoPersistente.svelte:331 | div class="alerta exito" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/persistente/ModalEventos.svelte:51 | div class="modal-telon" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/persistente/CrearObjetivo.svelte:142 | div class="modal-telon" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/persistente/CuentasCodex.svelte:110 | p class="error" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/persistente/FasesPrevistas.svelte:151 | div class="fp-error" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/persistente/FasesPrevistas.svelte:158 | p class="fp-error" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/persistente/DetalleObjetivo.svelte:272 | p class="resultado" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/persistente/ActividadEnVivo.svelte:262 | div class="vivo-alerta" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/persistente/AccionesFase.svelte:127 | p class="resultado" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/persistente/DiagnosticoProveedores.svelte:92 | div class="modal-telon" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/persistente/FasesResumen.svelte:65 | Selector de fases | Scroll a la fase seleccionada · inmediato | Scroll | conservada: mantiene visible la fase enfocada |
| src/lib/modulos/persistente/FasesResumen.svelte:143 | div class="detalle" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/persistente/FasesResumen.svelte:196 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/persistente/ModalDivision.svelte:72 | div class="modal-telon" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/persistente/MemoriaSemantica.svelte:61 | div class="modal-telon" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |

## Inspector

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/inspector/Carpeta.svelte:24 | ul | Opacidad · 200 ms (0 ms si supera ocho filas) · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/inspector/Inspector.svelte:69 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/inspector/Inspector.svelte:82 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |

## Launchpad

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/shell/MenuInicio.svelte:127 | dialog class="launchpad-fondo" | Opacidad · 180 ms · lineal | Directiva Svelte transition:fade | sí: señala aparición o cierre de la superficie |
| src/lib/shell/MenuInicio.svelte:212 | .launchpad | animation: zoom-in .28s cubic-bezier(.2,.8,.2,1) both · opacidad, escala y desplazamiento | Animación CSS | no: el cambio de estado basta |
| src/lib/shell/MenuInicio.svelte:230 | .aplicacion | animation: icono-aparece .32s cubic-bezier(.2,.8,.2,1) both · opacidad, escala y desplazamiento | Animación CSS | no: el cambio de estado basta |
| src/lib/shell/MenuInicio.svelte:230 | .aplicacion | animation-delay: calc(min(var(--orden),16) * 16ms) | Animación CSS | no: el cambio de estado basta |
| src/lib/shell/MenuInicio.svelte:237 | .favorito:hover | transform: scale(1.12) | Estado CSS | no: el estado es visible de inmediato |
| src/lib/shell/MenuInicio.svelte:247 | @keyframes zoom-in | opacity, transform · duración y curva en la regla que lo aplica | Definición @keyframes | no: efecto ornamental |
| src/lib/shell/MenuInicio.svelte:248 | @keyframes icono-aparece | opacity, transform · duración y curva en la regla que lo aplica | Definición @keyframes | no: efecto ornamental |
| src/lib/shell/MenuInicio.svelte:249 | :is(.favorito,.favorito:hover) | transform: none | Estado CSS | no: el estado es visible de inmediato |

## Móvil

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/movil/movil.css:84 | .movil-cta | transition: transform 0.12s | Transición CSS | no: el cambio de estado basta |
| src/movil/movil.css:88 | .movil-cta:active | transform: scale(0.98) | Estado CSS | no: el estado es visible de inmediato |
| src/movil/AppMovil.svelte:106 | p class="movil-sub" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/AppMovil.svelte:134 | main class="movil-cuerpo sin-barra" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/AppMovil.svelte:139 | main class="movil-cuerpo sin-barra" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/vistas/IngresoMovil.svelte:70 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/vistas/IngresoMovil.svelte:137 | p class="msg-err" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/vistas/EscanearQrMovil.svelte:90 | Escáner QR | Lee fotogramas de cámara · sin cambios visuales | requestAnimationFrame | conservada: detecta el código QR |
| src/movil/vistas/EscanearQrMovil.svelte:171 | p class="err-cod" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/vistas/EscanearQrMovil.svelte:181 | p class="err-cod" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/fde/AppFdeMovil.svelte:124 | p class="err-fde" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/fde/HojaNuevoFde.svelte:61 | div class="hoja-fondo" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/movil/fde/HojaNuevoFde.svelte:62 | div class="hoja-panel" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/fde/YoFdeMovil.svelte:38 | div class="yo-fde" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/fde/AvisosFdeMovil.svelte:24 | div class="bandeja" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/fde/InicioFdeMovil.svelte:31 | div class="fde-ini" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/fde/DetalleFdeMovil.svelte:180 | section class="movil-card det" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/fde/DetalleFdeMovil.svelte:208 | p class="renombrar-err" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/fde/DetalleFdeMovil.svelte:280 | p class="renombrar-err" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/fde/TrabajosFdeMovil.svelte:37 | div class="movil-card" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/empresario/MiTrabajoEmpresario.svelte:64 | div class="mi-trabajo" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/empresario/YoEmpresario.svelte:22 | div class="yo-emp" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/empresario/ContarProblema.svelte:136 | div class="contar" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/empresario/InicioEmpresario.svelte:31 | div class="emp-inicio" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/empresario/AppEmpresario.svelte:56 | p class="err-emp" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/componentes/BannerAvisoReal.svelte:28 | aside class="banner-real" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/movil/AppMovil.svelte:50 | Arranque en móvil | Dos cuadros para reactivar las transiciones CSS | requestAnimationFrame | no: solo habilitaba animaciones al montar |

## Navegador

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/internet/geometria.ts:29 | Vista web nativa | Sondeo por cuadro durante la transición de ventana · sin curva propia | requestAnimationFrame | sí: evita desalinear la vista nativa |
| src/lib/modulos/internet/geometria.ts:31 | Vista web nativa | Medición al desplazar o cambiar el tamaño · un cuadro · sin curva | Scroll y geometría / requestAnimationFrame | conservada: alinea la vista con el contenido |
| src/lib/modulos/internet/Navegador.svelte:76 | div class="error" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |

## Notas

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/notas/Notas.svelte:127 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/notas/Notas.svelte:133 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/notas/Notas.svelte:142 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/notas/Notas.svelte:161 | div class="confirmacion" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/notas/Notas.svelte:172 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |

## Notificaciones

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/ui/notificaciones/CentroNotificaciones.svelte:13 | div class="aviso {aviso.tipo}" | Opacidad y desplazamiento vertical · 160 ms · cubicOut | Directiva Svelte in:fly | sí: señala aparición o cierre de la superficie |
| src/lib/ui/notificaciones/CentroNotificaciones.svelte:13 | div class="aviso {aviso.tipo}" | Opacidad · 160 ms · lineal | Directiva Svelte out:fade | sí: señala aparición o cierre de la superficie |

## Permisos

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/permisos/AjustePermisos.svelte:17 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |

## Propuestas

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/propuesta/Propuesta.svelte:30 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |

## Proyectos

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/proyecto/Lista.svelte:70 | section class="trabajo vista-escritorio vidrio-vista" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/proyecto/Lista.svelte:139 | .mas-acciones | transition: opacity .15s var(--e-out) | Transición CSS | no: el cambio de estado basta |
| src/lib/modulos/proyecto/ArchivoDiff.svelte:38 | div class="lineas" | Opacidad · 200 ms (0 ms si supera ocho filas) · cubicOut | Directiva Svelte transition:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/proyecto/ArchivoDiff.svelte:47 | p class="nota" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/proyecto/EntregaPR.svelte:75 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/proyecto/PreparacionProyecto.svelte:75 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/proyecto/PreparacionProyecto.svelte:78 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/proyecto/Proyecto.svelte:98 | div class="contenido-pestana" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/proyecto/Proyecto.svelte:99 | div class="contenido-pestana" | Opacidad · 200 ms · cubicOut | Directiva Svelte in:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/proyecto/Proyecto.svelte:100 | div class="contenido-pestana" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/proyecto/DiffTarea.svelte:77 | div | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/proyecto/DiffTarea.svelte:80 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/proyecto/TableroProyecto.svelte:94 | Fases desplegadas | Opacidad y desplazamiento vertical · 180 ms · expo.out | element.animate | sí: señala la expansión |
| src/lib/modulos/proyecto/TableroProyecto.svelte:286 | :global(:root:root) .tablero :is(button, summary).control-vista | transition-property: transform, opacity | Transición CSS | no: el cambio de estado basta |
| src/lib/ui/animar.ts:79 | Pastilla del selector de Proyecto | Desplazamiento horizontal y escala · 720 ms · elastic.out | element.animate | sí: muestra el cambio de selección |
| src/lib/ui/animar.ts:110 | Apertura de un proyecto desde su tarjeta | Opacidad, escala y desplazamiento · 460 ms · expo.out | element.animate | sí: relaciona la tarjeta con la vista |

## Reuniones

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/reuniones/Reuniones.svelte:17 | section class="vista-app" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/reuniones/Reuniones.svelte:26 | div class="banda" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/reuniones/Reuniones.svelte:39 | div class="fila-lista" | Opacidad, desplazamiento vertical y escala · 200 ms (0 ms si supera ocho filas) · cubicOut | Directiva Svelte transition:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/reuniones/Reuniones.svelte:44 | div class="transcripcion" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave | no: el cambio visible ya da la señal |

## Tablero

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/tablero/Tablero.svelte:56 | p | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |

## Terminal

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/terminal/sesion.ts:66 | Terminal | Agrupa escrituras de salida · un cuadro · sin curva | requestAnimationFrame | conservada: procesa el texto de la terminal |

## Trabajos

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/trabajos/BannerAviso.svelte:29 | aside class="banner" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/trabajos/SelectorPlantilla.svelte:59 | p class="plantilla-err" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/trabajos/DetalleTrabajo.svelte:226 | p class="renombrar-err" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/trabajos/DetalleTrabajo.svelte:322 | p class="renombrar-err" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/trabajos/HojaNuevoTrabajo.svelte:45 | div class="hoja-fondo" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/trabajos/HojaNuevoTrabajo.svelte:48 | div class="hoja-panel" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/trabajos/HojaNuevoTrabajo.svelte:153 | @keyframes subir | transform, opacity · duración y curva en la regla que lo aplica | Definición @keyframes | no: definición sin uso |
| src/lib/modulos/trabajos/trabajos.css:48 | .trab-cta | transition: transform var(--t-rapido) | Transición CSS | no: el cambio de estado basta |
| src/lib/modulos/trabajos/trabajos.css:52 | .trab-cta:active | transform: scale(0.98) | Estado CSS | no: el estado es visible de inmediato |
| src/lib/modulos/trabajos/trabajos.css:126 | .trab-plegable summary::before | transition: transform 0.2s | Transición CSS | no: el cambio de estado basta |
| src/lib/modulos/trabajos/Trabajos.svelte:131 | p class="error" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/trabajos/Trabajos.svelte:135 | div class="contenido-vista" | Opacidad · 200 ms · cubicOut | Directiva Svelte transition:suave | no: el cambio visible ya da la señal |
| src/lib/modulos/trabajos/Trabajos.svelte:168 | dialog class="indice" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | sí: señala aparición o cierre de la superficie |
| src/lib/modulos/trabajos/VincularQr.svelte:80 | p class="err" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/trabajos/LoginFdeEscritorio.svelte:29 | p class="error" | Opacidad, desplazamiento vertical y escala · 200 ms · cubicOut | Directiva Svelte transition:suave\|global | no: el cambio visible ya da la señal |
| src/lib/modulos/trabajos/LoginFdeEscritorio.svelte:41 | .trazos g | animation: fluir 28s ease-in-out infinite alternate | Animación CSS | no: el cambio de estado basta |
| src/lib/modulos/trabajos/LoginFdeEscritorio.svelte:42 | @keyframes fluir | transform · duración y curva en la regla que lo aplica | Definición @keyframes | no: efecto ornamental |
| src/lib/modulos/trabajos/LoginFdeEscritorio.svelte:43 | :global([data-oculta]) .trazos g | animation-play-state: paused | Animación CSS | no: el cambio de estado basta |

## Trazas

| Archivo:línea | Elemento o componente | Propiedad, duración y curva | Tipo | ¿Tiene sentido? |
| --- | --- | --- | --- | --- |
| src/lib/modulos/lienzo/TrazaAgente.svelte:36 | Cabezal y barras de la corrida | Posición y tamaño · duración de la corrida o actualización en vivo · delta por cuadro | requestAnimationFrame | sí: comunica avance |
| src/lib/ui/TrazaAgente.svelte:70 | Cabezal durante la reproducción | Posición y avance de filas · duración de la corrida · delta por cuadro | requestAnimationFrame | sí: sigue el tiempo de reproducción |
| src/lib/ui/TrazaAgente.svelte:305 | [data-estado='running'] .relleno | animation: pulso 1.5s ease-in-out infinite alternate · opacidad | Animación CSS | conservada: indica actividad en curso |
| src/lib/ui/TrazaAgente.svelte:306 | @keyframes pulso | opacity · duración y curva en la regla que lo aplica | Definición @keyframes | conservada: fotogramas del indicador en curso |
| src/lib/ui/TrazaAgente.svelte:68 y src/lib/modulos/lienzo/TrazaAgente.svelte:30 | Reproducción de traza | Avance en los hitos registrados tras el cambio; sin interpolación | Reproducción de datos | conservada: permite reproducir, pausar y consultar la corrida |
