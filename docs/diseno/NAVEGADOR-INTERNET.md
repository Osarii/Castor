# Navegación por Internet en Quimera

«Buscar en navegador» en la barra superior abre una pestaña de aplicación y
un panel interno de navegación. El lanzador de paneles también ofrece Navegador.
En «Buscar o ejecutar», escribir una consulta muestra una opción para buscarla
en Internet. La barra del navegador acepta búsquedas de Google y direcciones
HTTP/HTTPS; un dominio sin protocolo utiliza HTTPS.

El panel incluye pestañas, atrás, adelante, recargar y controles de entrada
reales mediante el motor Chromium/CDP existente y su vista interactiva. Necesita
la aplicación de escritorio y Chrome, Edge o Chromium disponible en el equipo,
o `CASTOR_CHROMIUM_BIN` con la ruta del ejecutable. La versión web informa
cuando el puente nativo no está disponible.

`internet_browser` administra un perfil separado, sin repositorio ni acciones
de agentes. Cada montaje tiene una sesión propia; cerrar una sesión antigua
no puede cerrar un navegador recién abierto. El contenido externo se ejecuta
en Chromium, se presenta mediante capturas y no recibe IPC de Quimera.
El perfil se elimina al cerrar el navegador según el ciclo del motor existente.

El modo de diseño conserva su política local y su proxy de aislamiento. La
sesión de Internet permite HTTP/HTTPS, incluidas redirecciones y subrecursos,
sin habilitar esquemas ejecutables, archivos o credenciales en la URL.

Verificación: normalización de consultas, política separada, pruebas nativas
con Chromium y páginas controladas, comandos de interfaz aislados y regresiones
de navegación/diseño. La prueba adicional de HTTPS público se mantiene ignorada
por defecto: en este entorno falló con `net::ERR_TUNNEL_CONNECTION_FAILED`
debido al proxy de salida. No se desactiva la comprobación de certificados.
El ejecutable Tauri completo debe verificarse también en Windows/macOS.

## Revisión de interfaz e interacción

Se corrigieron los siguientes problemas tras la integración:

- Las búsquedas enviadas mientras había una navegación en curso se descartaban.
  Ahora se conserva la última consulta pendiente y se ejecuta al quedar libre.
- El sondeo de la página sobrescribía la dirección mientras se estaba editando.
  Ahora respeta el foco del campo y no muestra «Cargando» en cada sondeo.
- El panel del navegador podía exceder la altura de una ventana pequeña.
  Su contenido y visor se ajustan ahora a la altura disponible.
- La pestaña superior parecía activa aun cuando otra ventana tenía el foco.
- La búsqueda con teclado no seguía el orden visual de los grupos del menú.
- En anchuras de tableta, el nuevo acceso desplazaba el selector de tema fuera
  de la barra. La distribución compacta conserva los controles, incluso con
  tamaño de texto al 150 %.

Las regresiones se reproducen con navegación demorada, reloj controlado,
direcciones editadas sin enviar y ventanas de 390 a 1024 píxeles.
