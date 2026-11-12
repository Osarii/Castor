# Castor Estilos: Demostración del Marketplace de Style Packs

## 1. ¿Qué es esta demostración?

Esta implementación corresponde a una **demostración mínima y funcional** de una capacidad estratégica para Castor: un **marketplace de Style Packs** (sistemas visuales de diseño empaquetados) concebidos específicamente para que los agentes de IA los consuman al diseñar y programar interfaces de usuario.

### El problema que resuelve
Pedirle a un agente generador de código que cree una interfaz desde cero suele resultar en páginas genéricas, combinaciones cromáticas discordantes o decisiones tipográficas inconsistentes. En lugar de intentar que el modelo de lenguaje "invente" buen diseño mediante ensayo y error (lo que dispara el consumo de tokens y los ciclos de reparación), Castor le provee un **sistema de diseño cerrado y coherente** creado por diseñadores.

### Componentes entregados en esta fase
1. **Formato estructurado de Style Pack (`src/lib/estilos/schema.js`)**:
   - Metadatos: `id`, `nombre`, `autor`, `licencia` (personal | comercial | agencia), `precio_usd` (0 = gratis), `descripcion`.
   - Tokens formales: paleta de colores semánticos y permitidos, familias tipográficas autorizadas, escala de espaciado en múltiplos de 4/8px, escala de radios de esquina, y ancho máximo de contenedor.
   - Directivas: reglas verificables por pruebas automáticas y lista explícita de cosas que el agente debe evitar.
   - Fragmento de ejemplo representativo en HTML/CSS.
   - Validador estricto con pruebas unitarias en Bun.
2. **Tres Style Packs iniciales de Castor (`src/lib/estilos/packs.js`)**:
   - **Castor Minimal** (gratuito, licencia personal, $0 USD): minimalismo austero para interfaces ligeras.
   - **Castor Áurea** (premium de arquitectura, licencia comercial, $29 USD): estética editorial cálida y solemne con tipografías serif.
   - **Castor Monolito Técnico** (premium técnico, licencia agencia, $49 USD): modo oscuro de alta densidad para telemetría y consolas de agentes.
3. **Vista interactiva en la app Svelte (`EstilosView.svelte`)**:
   - Nuevo acceso en el riel lateral con ícono de paleta, respetando accesibilidad y modo de movimiento reducido.
   - Tarjetas con **vista previa viva** que aplican los tokens del pack en un lienzo en miniatura.
   - Filtros dinámicos por rango de precio (Todos / Gratis / De pago) y por tipo de licencia.
   - Botón «Obtener» (gratuito) y «Comprar (demo)» que registran el pack en la biblioteca local mediante un almacenamiento en `localStorage` tolerante a fallos.
   - Botón «Usar en un proyecto» para marcar el pack activo en el entorno del usuario.
   - Aviso permanente visible: `«Demostración: sin compras reales»`.
4. **Generador del prompt de estilo para agentes (`src/lib/estilos/prompt.js`)**:
   - Función pura en JavaScript que transforma cualquier pack en un bloque de instrucciones compacto (máximo ~1.500 caracteres).
   - Contador de caracteres en tiempo real y estimación aproximada de tokens consumidos en el contexto (~200 a ~280 tokens).
5. **Validador visual estático (`src/lib/estilos/validador.js`)**:
   - Algoritmo que inspecciona fragmentos CSS/HTML y detecta violaciones objetivas:
     - Colores no pertenecientes a la paleta permitida.
     - Radios de borde fuera de la escala establecida.
     - Contenedores que excedan el ancho máximo del pack.
     - Familias tipográficas no autorizadas.
   - Interfaz en vivo con botones de prueba para cargar ejemplos conformes y ejemplos con infracciones.

---

## 2. ¿Qué queda fuera en esta etapa?

Para mantener el alcance acotado y evitar dependencias innecesarias, los siguientes aspectos no forman parte de esta demo:
- **Pasarelas de pago y transacciones financieras**: no hay integración con Stripe, Lemon Squeezy ni cobros bancarios reales; las compras se simulan localmente en la biblioteca del usuario.
- **Cuentas y perfiles de diseñadores externos**: los tres packs actuales son estáticos y propiedad de Castor. No existe portal de registro de autores ni subida pública de packs.
- **Contratos legales y cesión de propiedad intelectual**: no se gestionan contratos jurídicos vinculantes ni liquidaciones de comisiones en red.
- **Peticiones de red y telemetría**: la funcionalidad opera 100% en local y offline, sin emitir eventos hacia servidores externos ni inflar el bundle principal.

---

## 4. Formato `.sp` (retirado) y plantillas zip

El formato compacto `.sp` y su compilador se probaron y se **retiraron del proyecto** el 11 de noviembre de 2026: no ahorró tokens y complicó el flujo. El análisis y las cifras están en [estilos-sp-descartado.md](estilos-sp-descartado.md). Los tres packs siguen existiendo como datos planos en `src/lib/estilos/packs.js`.

La ruta que lo reemplaza son las **plantillas zip con marcadores `{{campo}}`** (`src/lib/estilos/plantillas/`): el agente solo devuelve un JSON pequeño y el documento final pasa por `validarHtmlLibre`.

El siguiente hito natural consiste en evaluar empíricamente el ahorro generado por un Style Pack frente a la generación libre de frontend:

1. **Prueba A/B en la misma tarea**:
   - Definir una especificación de interfaz idéntica (ejemplo: "Página de inicio para un estudio de arquitectura con formulario de contacto y galería de proyectos").
   - **Condición A (Sin Style Pack)**: el agente recibe instrucciones generales de diseño sin tokens fijos.
   - **Condición B (Con Castor Áurea)**: el agente recibe el bloque de directivas generado por `generarPromptEstilo(CASTOR_AUREA)`.
2. **Métricas a registrar**:
   - **Tokens de entrada y salida**: verificar si la directiva compacta previene descripciones prolijas en turnos subsiguientes.
   - **Ciclos de reparación (repair loops)**: comparar el número de iteraciones necesarias para que el código pase el validador visual y las pruebas de accesibilidad.
   - **Fidelidad estética y cumplimiento**: verificar la tasa de éxito en el primer intento (*first-pass acceptance rate*).
