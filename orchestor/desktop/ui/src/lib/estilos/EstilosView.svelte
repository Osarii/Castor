<script>
  import { onMount } from 'svelte';
  import Palette from '@lucide/svelte/icons/palette';
  import Sparkles from '@lucide/svelte/icons/sparkles';
  import ShoppingBag from '@lucide/svelte/icons/shopping-bag';
  import Check from '@lucide/svelte/icons/check';
  import Copy from '@lucide/svelte/icons/copy';
  import Wand2 from '@lucide/svelte/icons/wand-2';
  import CheckCircle2 from '@lucide/svelte/icons/check-circle-2';
  import AlertCircle from '@lucide/svelte/icons/alert-circle';
  import ShieldCheck from '@lucide/svelte/icons/shield-check';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import Play from '@lucide/svelte/icons/play';
  import Code from '@lucide/svelte/icons/code';
  import Eye from '@lucide/svelte/icons/eye';

  import { STYLE_PACKS_CASTOR, STYLE_PACKS_POR_ID } from './packs.js';
  import { generarPromptEstilo, estimarTokens } from './prompt.js';
  import { validarCssVisual } from './validador.js';
  import { compilarPagina, resolverPack, COMPONENTES_BASE_AST } from './sp/compilar.js';
  import { validarPack } from './sp/pack.js';
  import {
    obtenerBiblioteca,
    estaEnBiblioteca,
    agregarABiblioteca,
    obtenerPackActivo,
    guardarPackActivo,
  } from './biblioteca.js';

  // Estados reactivos principales
  let filtroPrecio = $state('todos'); // 'todos' | 'gratis' | 'pago'
  let filtroLicencia = $state('todas'); // 'todas' | 'personal' | 'comercial' | 'agencia'
  let packSeleccionadoId = $state('castor-minimal');

  let biblioteca = $state([]);
  let packActivo = $state('castor-minimal');

  let pestana = $state('compilador'); // 'compilador' | 'instrucciones' | 'validador' | 'tokens'
  let cssParaValidar = $state('');
  let notificacion = $state(null);
  let timeoutNotificacion = null;
  let copiado = $state(false);

  // Estados del compilador determinista .sp
  let specParaCompilar = $state(
    `pack castor-minimal\nnav enlaces="Inicio,Proyectos,Contacto" marca="Castor Estudio"\nhero titulo="Diseño Esencial" subtitulo="Interfaces coherentes construidas a partir de directivas concisas." cta=button.primary("Ver proyectos")\ngrid card.proyecto x3 titulo="Proyecto" descripcion="Solución accesible y compacta." etiqueta="2026"\nfooter texto="© 2026 Castor Estilos · Demostración sin compras reales"`
  );
  let permitirRaw = $state(false);
  let resultadoCompilacion = $state(null);
  let errorCompilacion = $state(null);
  let subPestanaCompilador = $state('vista'); // 'vista' | 'html' | 'css'

  // Inicialización segura en cliente
  onMount(() => {
    biblioteca = obtenerBiblioteca();
    packActivo = obtenerPackActivo() || 'castor-minimal';
    packSeleccionadoId = packActivo;
    const pack = STYLE_PACKS_POR_ID[packSeleccionadoId] || STYLE_PACKS_CASTOR[0];
    cssParaValidar = pack.ejemplo;
    cargarEjemploValido();
  });

  function avisar(mensaje, tipo = 'info') {
    if (timeoutNotificacion) clearTimeout(timeoutNotificacion);
    notificacion = { mensaje, tipo };
    timeoutNotificacion = setTimeout(() => {
      notificacion = null;
    }, 3800);
  }

  // Pack seleccionado actualmente para inspección y validación
  let packSeleccionado = $derived(
    STYLE_PACKS_POR_ID[packSeleccionadoId] || STYLE_PACKS_CASTOR[0]
  );

  // Catálogo filtrado
  let packsFiltrados = $derived(
    STYLE_PACKS_CASTOR.filter((p) => {
      if (filtroPrecio === 'gratis' && p.precio_usd > 0) return false;
      if (filtroPrecio === 'pago' && p.precio_usd === 0) return false;
      if (filtroLicencia !== 'todas' && p.licencia !== filtroLicencia) return false;
      return true;
    })
  );

  // Prompt generado e indicadores de tokens
  let promptGenerado = $derived(generarPromptEstilo(packSeleccionado));
  let advertenciasPack = $derived(validarPack(resolverPack(packSeleccionadoId), { componentes: COMPONENTES_BASE_AST }).advertencias);
  let caracteresPrompt = $derived(promptGenerado.length);
  let tokensAproximados = $derived(estimarTokens(promptGenerado));

  // Resultado de validación visual reactivo
  let resultadoValidacion = $derived(validarCssVisual(cssParaValidar, packSeleccionado));

  function seleccionarPack(id) {
    packSeleccionadoId = id;
    const pack = STYLE_PACKS_POR_ID[id];
    if (pack) {
      cssParaValidar = pack.ejemplo;
    }
    if (specParaCompilar.startsWith('pack ')) {
      specParaCompilar = specParaCompilar.replace(/^pack\s+[a-zA-Z0-9_-]+/, `pack ${id}`);
    }
    ejecutarCompilacion();
  }

  function ejecutarCompilacion() {
    errorCompilacion = null;
    try {
      const res = compilarPagina(specParaCompilar, {
        packPredeterminado: packSeleccionadoId,
        permitirRaw,
      });
      const val = validarCssVisual(res.css, packSeleccionado);
      resultadoCompilacion = {
        ...res,
        validacion: val,
        caracteresSpec: specParaCompilar.length,
        caracteresDoc: res.documentoCompleto.length,
      };
    } catch (err) {
      errorCompilacion = err.message;
      resultadoCompilacion = null;
    }
  }

  function cargarEjemploValido() {
    specParaCompilar = `pack ${packSeleccionadoId}
nav enlaces="Inicio,Proyectos,Contacto" marca="Castor Estudio"
hero titulo="Diseño y Construcción" subtitulo="Creamos productos digitales coherentes y medidos." cta=button.primary("Ver proyectos", href="#proyectos")
grid card.proyecto x3 titulo="Proyecto" descripcion="Solución de interfaz sobria y accesible." etiqueta="2026"
form etiqueta_nombre="Nombre" placeholder_nombre="Ana García" etiqueta_mensaje="Mensaje" placeholder_mensaje="Describe tu proyecto..." boton="Contactar"
footer texto="© 2026 Castor Estilos · Demostración sin compras reales"`;
    ejecutarCompilacion();
    avisar('Especificación conforme cargada.', 'info');
  }

  function cargarEjemploErrorId() {
    specParaCompilar = `pack ${packSeleccionadoId}
nav enlaces="Inicio,Contacto"
heroo titulo="Componente con error tipográfico" subtitulo="heroo en lugar de hero"
footer texto="Fin"`;
    ejecutarCompilacion();
    avisar('Ejemplo con error de id cargado.', 'alerta');
  }

  function cargarEjemploCssInvalido() {
    specParaCompilar = `pack ${packSeleccionadoId}
nav enlaces="Inicio,Contacto"
raw {
  <div style="padding: 24px; color: red; background: hsl(0, 100%, 50%); font: 14px Comic Sans;">
    Texto con color nombrado "red", fondo "hsl()" y fuente "Comic Sans" en abreviatura font.
  </div>
}
footer texto="© 2026"`;
    ejecutarCompilacion();
    avisar('Ejemplo con CSS fuera de norma cargado.', 'alerta');
  }

  function adquirirPack(pack) {
    agregarABiblioteca(pack.id);
    biblioteca = obtenerBiblioteca();
    if (pack.precio_usd === 0) {
      avisar(`¡"${pack.nombre}" agregado con éxito a tu biblioteca local!`, 'exito');
    } else {
      avisar(`¡"${pack.nombre}" adquirido en modo demostración ($${pack.precio_usd} USD)! Ahora está en tu biblioteca.`, 'exito');
    }
  }

  function activarPack(pack) {
    guardarPackActivo(pack.id);
    packActivo = pack.id;
    packSeleccionadoId = pack.id;
    avisar(`"${pack.nombre}" configurado como el Style Pack activo para el próximo proyecto.`, 'exito');
  }

  async function copiarInstrucciones() {
    try {
      if (navigator.clipboard) {
        await navigator.clipboard.writeText(promptGenerado);
        copiado = true;
        avisar('Instrucciones copiadas al portapapeles.', 'exito');
        setTimeout(() => {
          copiado = false;
        }, 2000);
      }
    } catch {
      avisar('No se pudo copiar automáticamente. Puedes seleccionarlo manualmente.', 'alerta');
    }
  }

  function cargarEjemploConforme() {
    cssParaValidar = packSeleccionado.ejemplo;
    avisar('Ejemplo conforme cargado.', 'info');
  }

  function cargarEjemploConInfracciones() {
    if (packSeleccionado.id === 'castor-minimal') {
      cssParaValidar = `<div style="max-width: 1800px; margin: 0 auto; padding: 24px; background: #ff007f; color: #111827; border-radius: 35px; font-family: 'Comic Sans MS', cursive;">
  <h1 style="font-size: 28px; color: #00ffcc;">Título con fuentes y colores fuera de norma</h1>
  <p style="color: #6b7280; font-size: 14px;">Este fragmento contiene 4 infracciones de tokens y directivas.</p>
</div>`;
    } else if (packSeleccionado.id === 'castor-aurea') {
      cssParaValidar = `<div style="max-width: 1600px; padding: 20px; background: #000000; border-radius: 20px; font-family: Arial, sans-serif;">
  <h1 style="color: #ff3300; font-family: 'Courier New', monospace;">Estilo que ignora la identidad editorial</h1>
</div>`;
    } else {
      cssParaValidar = `<div style="max-width: 1920px; background: #ffffff; color: #000000; border-radius: 18px; font-family: 'Times New Roman', serif;">
  <h2 style="color: #e11d48;">Fondo blanco y serif en consola técnica</h2>
</div>`;
    }
    avisar('Ejemplo con infracciones cargado para probar la verificación.', 'alerta');
  }
</script>

<div class="estilos-contenedor" role="region" aria-label="Catálogo de Style Packs">
  <!-- Cabecera principal -->
  <header class="estilos-cabecera">
    <div class="cabecera-titulos">
      <div class="titulo-con-badge">
        <h1>Castor Estilos</h1>
        <span class="badge-demo" role="status">Demostración: sin compras reales</span>
      </div>
      <p class="subtitulo">
        Sistemas visuales empaquetados por diseñadores para dirigir a los agentes de IA al generar interfaces.
        Cada pack contiene paleta, escalas, componentes, reglas verificables y restricciones.
      </p>
    </div>

    {#if notificacion}
      <div class="notificacion-flotante notif-{notificacion.tipo}" role="status" aria-live="polite">
        {#if notificacion.tipo === 'exito'}
          <CheckCircle2 size={16}/>
        {:else if notificacion.tipo === 'alerta'}
          <AlertCircle size={16}/>
        {:else}
          <ShieldCheck size={16}/>
        {/if}
        <span>{notificacion.mensaje}</span>
      </div>
    {/if}
  </header>

  <!-- Barra de Filtros y Estado Activo -->
  <section class="estilos-barra-controles" aria-label="Filtros del catálogo">
    <div class="grupo-filtros">
      <span class="etiqueta-filtro">Precio:</span>
      <div class="botones-segmentados" role="group" aria-label="Filtrar por precio">
        <button
          type="button"
          class:activo={filtroPrecio === 'todos'}
          onclick={() => (filtroPrecio = 'todos')}
        >
          Todos
        </button>
        <button
          type="button"
          class:activo={filtroPrecio === 'gratis'}
          onclick={() => (filtroPrecio = 'gratis')}
        >
          Gratis ($0)
        </button>
        <button
          type="button"
          class:activo={filtroPrecio === 'pago'}
          onclick={() => (filtroPrecio = 'pago')}
        >
          De pago
        </button>
      </div>

      <span class="etiqueta-filtro margen-izq">Licencia:</span>
      <div class="botones-segmentados" role="group" aria-label="Filtrar por licencia">
        <button
          type="button"
          class:activo={filtroLicencia === 'todas'}
          onclick={() => (filtroLicencia = 'todas')}
        >
          Todas
        </button>
        <button
          type="button"
          class:activo={filtroLicencia === 'personal'}
          onclick={() => (filtroLicencia = 'personal')}
        >
          Personal
        </button>
        <button
          type="button"
          class:activo={filtroLicencia === 'comercial'}
          onclick={() => (filtroLicencia = 'comercial')}
        >
          Comercial
        </button>
        <button
          type="button"
          class:activo={filtroLicencia === 'agencia'}
          onclick={() => (filtroLicencia = 'agencia')}
        >
          Agencia
        </button>
      </div>
    </div>

    <div class="estado-proyecto-activo">
      <span class="indicador-punto" aria-hidden="true">●</span>
      <span class="texto-activo">
        Estilo activo en proyecto:
        <strong>{STYLE_PACKS_POR_ID[packActivo]?.nombre || 'Ninguno'}</strong>
      </span>
    </div>
  </section>

  <!-- Cuadrícula de Tarjetas de Style Packs -->
  <section class="estilos-rejilla" aria-label="Listado de Style Packs">
    {#each packsFiltrados as pack (pack.id)}
      {@const adquirido = biblioteca.includes(pack.id)}
      {@const esActivo = packActivo === pack.id}
      {@const esSeleccionado = packSeleccionadoId === pack.id}

      <article
        class="tarjeta-pack"
        class:seleccionada={esSeleccionado}
        class:activo={esActivo}
      >
        <div class="tarjeta-cabecera">
          <div>
            <div class="linea-titulo">
              <h2 class="pack-nombre">{pack.nombre}</h2>
              {#if esActivo}
                <span class="etiqueta-activo" title="Este estilo guiará al agente en las próximas tareas">Activo</span>
              {/if}
            </div>
            <p class="pack-autor">por {pack.autor}</p>
          </div>

          <div class="pack-precios">
            {#if pack.precio_usd === 0}
              <span class="badge-precio precio-gratis">Gratis</span>
            {:else}
              <span class="badge-precio precio-pago">${pack.precio_usd} USD</span>
            {/if}
            <span class="badge-licencia">{pack.licencia}</span>
          </div>
        </div>

        <p class="pack-descripcion">{pack.descripcion}</p>

        <!-- Vista previa viva con los tokens del pack -->
        <div
          class="pack-preview-viva"
          style="
            background: {pack.tokens.colores.fondo};
            color: {pack.tokens.colores.texto};
            border-color: {pack.tokens.colores.borde};
            border-radius: {Math.min(pack.tokens.radios[1] || 4, 8)}px;
          "
          aria-label="Vista previa de {pack.nombre}"
        >
          <div
            class="preview-card-interna"
            style="
              background: {pack.tokens.colores.superficie};
              border: 1px solid {pack.tokens.colores.borde};
              border-radius: {Math.min(pack.tokens.radios[1] || 4, 6)}px;
            "
          >
            <div class="preview-mini-header">
              <span
                class="preview-acento-dot"
                style="background: {pack.tokens.colores.acento};"
              ></span>
              <span
                class="preview-tag"
                style="color: {pack.tokens.colores.texto_atenuado}; font-size: 11px;"
              >
                Muestra viva de tokens
              </span>
            </div>

            <h3
              class="preview-h3"
              style="
                font-family: {pack.tokens.fuentes.encabezados};
                color: {pack.tokens.colores.texto};
              "
            >
              {pack.nombre}
            </h3>

            <!-- Muestrario de paleta de colores del pack -->
            <div class="preview-paleta" title="Paleta de colores autorizada">
              {#each pack.tokens.colores.permitidos.slice(0, 6) as col}
                <span
                  class="paleta-swatch"
                  style="background: {col}; border: 1px solid {col === '#ffffff' ? '#d1d5db' : 'transparent'};"
                  title={col}
                ></span>
              {/each}
            </div>

            <div class="preview-pie">
              <button
                type="button"
                tabindex="-1"
                class="preview-boton"
                style="
                  background: {pack.tokens.colores.primario};
                  color: {pack.tokens.colores.fondo};
                  border-radius: {Math.min(pack.tokens.radios[1] || 4, 6)}px;
                "
              >
                Botón muestra
              </button>
              <span
                class="preview-meta"
                style="color: {pack.tokens.colores.texto_atenuado};"
              >
                max {pack.tokens.ancho_maximo}px
              </span>
            </div>
          </div>
        </div>

        <!-- Acciones de la tarjeta -->
        <div class="tarjeta-acciones">
          <button
            type="button"
            class="btn-inspeccionar"
            class:resaltado={esSeleccionado}
            onclick={() => seleccionarPack(pack.id)}
            aria-label="Inspeccionar tokens e instrucciones de {pack.nombre}"
          >
            <Palette size={15}/>
            <span>{esSeleccionado ? 'Inspeccionando' : 'Inspeccionar'}</span>
          </button>

          {#if !adquirido}
            {#if pack.precio_usd === 0}
              <button
                type="button"
                class="btn-adquirir btn-gratis"
                onclick={() => adquirirPack(pack)}
                aria-label="Obtener pack gratuito {pack.nombre}"
              >
                <Sparkles size={15}/>
                <span>Obtener</span>
              </button>
            {:else}
              <button
                type="button"
                class="btn-adquirir btn-compra"
                onclick={() => adquirirPack(pack)}
                aria-label="Comprar pack {pack.nombre} en modo demostración"
              >
                <ShoppingBag size={15}/>
                <span>Comprar (demo)</span>
              </button>
            {/if}
          {:else}
            <span class="en-biblioteca-badge" title="Este pack ya está en tu biblioteca local">
              <Check size={14}/>
              <span>En biblioteca</span>
            </span>

            {#if !esActivo}
              <button
                type="button"
                class="btn-usar"
                onclick={() => activarPack(pack)}
                aria-label="Usar {pack.nombre} en el próximo proyecto"
              >
                <Wand2 size={14}/>
                <span>Usar en proyecto</span>
              </button>
            {:else}
              <span class="pack-en-uso-badge">En uso</span>
            {/if}
          {/if}
        </div>
      </article>
    {/each}
  </section>

  <!-- Panel Inferior de Inspección y Validación -->
  <section class="estilos-inspector" aria-label="Herramientas e inspección del Style Pack">
    <div class="inspector-pestanas" role="tablist">
      <button
        type="button"
        role="tab"
        aria-selected={pestana === 'compilador'}
        class:elegida={pestana === 'compilador'}
        onclick={() => (pestana = 'compilador')}
      >
        <span>Compilador de páginas .sp</span>
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={pestana === 'instrucciones'}
        class:elegida={pestana === 'instrucciones'}
        onclick={() => (pestana = 'instrucciones')}
      >
        <span>Vista previa de las instrucciones ({packSeleccionado.nombre})</span>
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={pestana === 'validador'}
        class:elegida={pestana === 'validador'}
        onclick={() => (pestana = 'validador')}
      >
        <span>Validador visual mínimo</span>
        {#if !resultadoValidacion.cumple}
          <span class="contador-infracciones">{resultadoValidacion.incumplimientos.length}</span>
        {/if}
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={pestana === 'tokens'}
        class:elegida={pestana === 'tokens'}
        onclick={() => (pestana = 'tokens')}
      >
        <span>Tokens y reglas verificables</span>
      </button>
    </div>

    <!-- Pestaña 0: Compilador determinista .sp -->
    {#if pestana === 'compilador'}
      <div class="panel-compilador">
        <div class="compilador-explicacion">
          <div>
            <h3>Compilador determinista de páginas .sp</h3>
            <p>
              El agente no escribe HTML/CSS prolijo: redacta solo una especificación concisa con identificadores
              legibles. El compilador determinista de Castor ensambla el HTML y CSS verificable según el pack <strong>{packSeleccionado.nombre}</strong>.
            </p>
          </div>

          <div class="compilador-acciones-rapidas">
            <label><input type="checkbox" bind:checked={permitirRaw} onchange={ejecutarCompilacion} /> Permitir raw</label>
            <button
              type="button"
              class="btn-secundario"
              onclick={cargarEjemploValido}
              title="Cargar especificación .sp completa y conforme"
            >
              Cargar ejemplo válido
            </button>
            <button
              type="button"
              class="btn-secundario btn-infraccion"
              onclick={cargarEjemploErrorId}
              title="Probar rechazo de id de componente desconocido con sugerencia"
            >
              Probar error de ID
            </button>
            <button
              type="button"
              class="btn-secundario btn-infraccion"
              onclick={cargarEjemploCssInvalido}
              title="Probar código con infracciones cromáticas y tipográficas"
            >
              Probar CSS fuera de norma
            </button>
            <button
              type="button"
              class="btn-primario-accion"
              onclick={ejecutarCompilacion}
            >
              <Play size={14}/>
              <span>Compilar</span>
            </button>
          </div>
        </div>

        <div class="compilador-grid-area">
          <div class="compilador-editor-col">
            <div class="editor-header">
              <label for="spec-textarea" class="editor-label">Especificación .sp de la página:</label>
              <span class="editor-meta">{specParaCompilar.length} caracteres</span>
            </div>
            <textarea
              id="spec-textarea"
              bind:value={specParaCompilar}
              placeholder="Escribe la especificación de página .sp..."
              rows="12"
              class="textarea-codigo"
              spellcheck="false"
            ></textarea>
          </div>

          <div class="compilador-salida-col">
            {#if errorCompilacion}
              <div class="caja-error-compilador" role="alert">
                <div class="error-icono">
                  <AlertCircle size={22}/>
                </div>
                <div class="error-texto">
                  <h4>Error de compilación rechazado</h4>
                  <p class="error-mensaje">{errorCompilacion}</p>
                  <p class="error-ayuda">
                    Los identificadores de componente, variantes y huecos obligatorios son validados estrictamente
                    para asegurar determinismo.
                  </p>
                </div>
              </div>
            {:else if resultadoCompilacion}
              <div class="salida-compilada-wrapper">
                <div class="salida-header">
                  <div class="badges-resultado">
                    {#if resultadoCompilacion.validacion.cumple}
                      <span class="badge-veredicto cumple" title="El CSS generado respeta todos los tokens del pack">
                        <CheckCircle2 size={14}/>
                        <span>Cumple tokens ({resultadoCompilacion.validacion.estadisticas.colores} colores)</span>
                      </span>
                    {:else}
                      <span class="badge-veredicto falla" title="Se detectaron infracciones de tokens en el CSS">
                        <AlertCircle size={14}/>
                        <span>No cumple ({resultadoCompilacion.validacion.incumplimientos.length} {resultadoCompilacion.validacion.incumplimientos.length === 1 ? 'infracción' : 'infracciones'})</span>
                      </span>
                    {/if}

                    <span class="badge-ahorro">
                      {resultadoCompilacion.caracteresSpec} car. .sp → {resultadoCompilacion.caracteresDoc} car. generados
                      ({Math.max(0, Math.round((1 - resultadoCompilacion.caracteresSpec / resultadoCompilacion.caracteresDoc) * 100))}% menos caracteres)
                    </span>
                  </div>

                  <div class="subpestanas-salida" role="tablist">
                    <button
                      type="button"
                      class:elegida={subPestanaCompilador === 'vista'}
                      onclick={() => (subPestanaCompilador = 'vista')}
                    >
                      <Eye size={13}/>
                      <span>Vista previa viva</span>
                    </button>
                    <button
                      type="button"
                      class:elegida={subPestanaCompilador === 'html'}
                      onclick={() => (subPestanaCompilador = 'html')}
                    >
                      <Code size={13}/>
                      <span>HTML ({resultadoCompilacion.html.length} c)</span>
                    </button>
                    <button
                      type="button"
                      class:elegida={subPestanaCompilador === 'css'}
                      onclick={() => (subPestanaCompilador = 'css')}
                    >
                      <span>CSS y Tokens</span>
                    </button>
                  </div>
                </div>

                {#if !resultadoCompilacion.validacion.cumple}
                  <div class="infracciones-compilador">
                    <ul>
                      {#each resultadoCompilacion.validacion.incumplimientos as inc}
                        <li>{inc}</li>
                      {/each}
                    </ul>
                  </div>
                {/if}

                <div class="contenido-salida-pestana">
                  {#if subPestanaCompilador === 'vista'}
                    <iframe
                      class="iframe-preview-compilador"
                      sandbox="allow-same-origin"
                      srcdoc={resultadoCompilacion.documentoCompleto}
                      title="Vista previa viva de la página compilada con {packSeleccionado.nombre}"
                    ></iframe>
                  {:else if subPestanaCompilador === 'html'}
                    <pre class="bloque-codigo-salida"><code>{resultadoCompilacion.html}</code></pre>
                  {:else if subPestanaCompilador === 'css'}
                    <pre class="bloque-codigo-salida"><code>{resultadoCompilacion.tokensCss}{resultadoCompilacion.css}</code></pre>
                  {/if}
                </div>
              </div>
            {/if}
          </div>
        </div>
      </div>
    {/if}

    <!-- Pestaña 1: Prompt e Instrucciones -->
    {#if pestana === 'instrucciones'}
      <div class="panel-instrucciones">
        <div class="instrucciones-cabecera">
          <div>
            <h3>Directiva visual para el agente de frontend</h3>
            <p>
              Este bloque conciso se inyecta automáticamente en el contexto del agente de frontend
              para guiar la estructura de la interfaz sin exceder el presupuesto de contexto.
            </p>
          </div>

          <div class="metricas-prompt">
            <span class="metrica-item" title="Longitud en caracteres de la directiva">
              <strong>{caracteresPrompt}</strong> / 1.500 caracteres
            </span>
            <span class="metrica-separador">·</span>
            <span class="metrica-item" title="Tokens aproximados consumidos por el bloque">
              ~<strong>{tokensAproximados}</strong> tokens
            </span>

            <button
              type="button"
              class="btn-copiar"
              onclick={copiarInstrucciones}
              aria-label="Copiar directiva al portapapeles"
            >
              {#if copiado}
                <Check size={14}/>
                <span>Copiado</span>
              {:else}
                <Copy size={14}/>
                <span>Copiar</span>
              {/if}
            </button>
          </div>
        </div>

        {#if advertenciasPack.length}<div class="infracciones-compilador" role="status"><strong>Advertencias del pack</strong><ul>{#each advertenciasPack as advertencia}<li>{advertencia}</li>{/each}</ul></div>{/if}
        <pre class="bloque-codigo-prompt" role="region" aria-label="Texto de la directiva visual"><code>{promptGenerado}</code></pre>
      </div>
    {/if}

    <!-- Pestaña 2: Validador Visual Mínimo -->
    {#if pestana === 'validador'}
      <div class="panel-validador">
        <div class="validador-explicacion">
          <div>
            <h3>Verificación visual automatizada</h3>
            <p>
              Castor no confía ciegamente en lo que el agente afirma haber generado. Comprueba si el
              código HTML/CSS respeta la paleta autorizada, la escala de radios, el ancho máximo y las tipografías
              del pack <strong>{packSeleccionado.nombre}</strong>.
            </p>
          </div>

          <div class="validador-acciones-rapidas">
            <button
              type="button"
              class="btn-secundario"
              onclick={cargarEjemploConforme}
              title="Carga un fragmento que cumple con todas las reglas"
            >
              Cargar ejemplo conforme
            </button>
            <button
              type="button"
              class="btn-secundario btn-infraccion"
              onclick={cargarEjemploConInfracciones}
              title="Carga un fragmento con colores y radios deliberadamente fuera de norma"
            >
              Cargar ejemplo con infracciones
            </button>
          </div>
        </div>

        <div class="validador-editor-area">
          <label for="validador-textarea" class="sr-only">Código HTML o CSS a validar</label>
          <textarea
            id="validador-textarea"
            bind:value={cssParaValidar}
            placeholder="Pega aquí el CSS o fragmento HTML generado por el agente..."
            rows="7"
            class="textarea-codigo"
            spellcheck="false"
          ></textarea>
        </div>

        <!-- Veredicto de cumplimiento -->
        <div
          class="resultado-caja"
          class:resultado-cumple={resultadoValidacion.cumple}
          class:resultado-falla={!resultadoValidacion.cumple}
          role="status"
          aria-live="polite"
        >
          <div class="resultado-encabezado">
            {#if resultadoValidacion.cumple}
              <div class="icono-resultado icono-exito">
                <CheckCircle2 size={20}/>
              </div>
              <div>
                <h4 class="resultado-titulo">Cumple</h4>
                <p class="resultado-sub">
                  El código generado respeta la paleta ({resultadoValidacion.estadisticas.colores} colores revisados),
                  radios ({resultadoValidacion.estadisticas.radios}) y límites del Style Pack.
                </p>
              </div>
            {:else}
              <div class="icono-resultado icono-error">
                <AlertCircle size={20}/>
              </div>
              <div>
                <h4 class="resultado-titulo">
                  No cumple ({resultadoValidacion.incumplimientos.length} {resultadoValidacion.incumplimientos.length === 1 ? 'infracción' : 'infracciones'})
                </h4>
                <p class="resultado-sub">
                  Se encontraron elementos visuales fuera de los tokens autorizados por {packSeleccionado.nombre}.
                </p>
              </div>
            {/if}
          </div>

          {#if !resultadoValidacion.cumple}
            <ul class="lista-infracciones">
              {#each resultadoValidacion.incumplimientos as inc, i}
                <li>
                  <span class="num-inc">{i + 1}.</span>
                  <span>{inc}</span>
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      </div>
    {/if}

    <!-- Pestaña 3: Tokens y Directivas -->
    {#if pestana === 'tokens'}
      <div class="panel-tokens">
        <div class="rejilla-tokens">
          <div class="columna-tokens">
            <h4>Colores permitidos ({packSeleccionado.tokens.colores.permitidos.length})</h4>
            <div class="lista-swatches">
              {#each packSeleccionado.tokens.colores.permitidos as col}
                <div class="item-swatch">
                  <span
                    class="swatch-muestra"
                    style="background: {col}; border: 1px solid {col === '#ffffff' ? '#d1d5db' : '#303137'};"
                  ></span>
                  <code class="swatch-hex">{col}</code>
                </div>
              {/each}
            </div>

            <h4 class="margen-arriba">Escalas y límites</h4>
            <ul class="lista-detalle">
              <li><strong>Espaciado:</strong> {packSeleccionado.tokens.espaciado.map((e) => `${e}px`).join(', ')}</li>
              <li><strong>Radios:</strong> {packSeleccionado.tokens.radios.map((r) => `${r}px`).join(', ')}</li>
              <li><strong>Ancho máximo:</strong> {packSeleccionado.tokens.ancho_maximo}px</li>
              <li><strong>Tipografías:</strong> {packSeleccionado.tokens.fuentes.permitidas.join(', ')}</li>
            </ul>
          </div>

          <div class="columna-reglas">
            <h4>Reglas verificables por Castor</h4>
            <ul class="lista-reglas-verificables">
              {#each packSeleccionado.reglas.verificables as regla}
                <li>
                  <ShieldCheck size={15} class="icono-regla"/>
                  <span>{regla}</span>
                </li>
              {/each}
            </ul>

            <h4 class="margen-arriba">Qué debe evitar el agente</h4>
            <ul class="lista-reglas-evitar">
              {#each packSeleccionado.reglas.evitar as evitar}
                <li>
                  <AlertCircle size={15} class="icono-evitar"/>
                  <span>{evitar}</span>
                </li>
              {/each}
            </ul>
          </div>
        </div>
      </div>
    {/if}
  </section>
</div>

<style>
  .estilos-contenedor {
    padding: 24px 32px;
    display: flex;
    flex-direction: column;
    gap: 24px;
    max-width: 1360px;
    margin: 0 auto;
    width: 100%;
    overflow-y: auto;
  }

  .estilos-cabecera {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 16px;
    flex-wrap: wrap;
  }

  .titulo-con-badge {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
  }

  h1 {
    font-size: 26px;
    font-weight: 600;
    letter-spacing: -0.02em;
    color: var(--text-main);
    margin: 0;
  }

  .badge-demo {
    font-size: 11px;
    font-weight: 500;
    padding: 4px 10px;
    border-radius: 9999px;
    background: var(--alerta-bg, #2a2012);
    color: var(--alerta-fg, #f59e0b);
    border: 1px solid var(--alerta-border, #784a0c);
    letter-spacing: 0.02em;
  }

  .subtitulo {
    font-size: 14px;
    color: var(--text-muted);
    margin: 6px 0 0;
    max-width: 820px;
    line-height: 1.5;
  }

  .notificacion-flotante {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 14px;
    border-radius: 8px;
    font-size: 13px;
    animation: aparecer 0.2s ease-out;
  }

  .notif-exito {
    background: var(--exito-bg);
    color: var(--exito-fg);
    border: 1px solid var(--exito-border);
  }

  .notif-alerta {
    background: var(--alerta-bg);
    color: var(--alerta-fg);
    border: 1px solid var(--alerta-border);
  }

  .notif-info {
    background: var(--accent-soft);
    color: var(--accent);
    border: 1px solid var(--border-color);
  }

  /* Barra de Controles y Filtros */
  .estilos-barra-controles {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 16px;
    padding: 12px 16px;
    background: var(--bg-surface);
    border: 1px solid var(--border-color);
    border-radius: 10px;
    flex-wrap: wrap;
  }

  .grupo-filtros {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }

  .etiqueta-filtro {
    font-size: 12px;
    color: var(--text-muted);
    font-weight: 500;
  }

  .margen-izq {
    margin-left: 12px;
  }

  .botones-segmentados {
    display: inline-flex;
    background: var(--bg-subtle);
    padding: 3px;
    border-radius: 8px;
    gap: 2px;
  }

  .botones-segmentados button {
    border: 0;
    background: transparent;
    color: var(--text-muted);
    font-size: 12px;
    padding: 5px 10px;
    border-radius: 6px;
    cursor: pointer;
    transition: background 0.15s ease, color 0.15s ease;
  }

  .botones-segmentados button.activo {
    background: var(--bg-surface);
    color: var(--text-main);
    font-weight: 550;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.2);
  }

  .estado-proyecto-activo {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--text-secondary);
  }

  .indicador-punto {
    color: #10b981;
    font-size: 10px;
  }

  /* Rejilla de Style Packs */
  .estilos-rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(340px, 1fr));
    gap: 20px;
  }

  .tarjeta-pack {
    background: var(--bg-surface);
    border: 1px solid var(--border-color);
    border-radius: 12px;
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    position: relative;
    transition: border-color 0.2s ease, box-shadow 0.2s ease;
  }

  .tarjeta-pack:hover {
    border-color: var(--border-strong);
  }

  .tarjeta-pack.seleccionada {
    border-color: var(--accent);
    box-shadow: 0 0 0 1px var(--accent);
  }

  .tarjeta-pack.activo {
    border-color: #10b981;
  }

  .tarjeta-cabecera {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 12px;
  }

  .linea-titulo {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .pack-nombre {
    font-size: 17px;
    font-weight: 600;
    color: var(--text-main);
    margin: 0;
  }

  .etiqueta-activo {
    font-size: 10px;
    font-weight: 600;
    background: #064e3b;
    color: #6ee7b7;
    padding: 2px 6px;
    border-radius: 4px;
    text-transform: uppercase;
  }

  .pack-autor {
    font-size: 12px;
    color: var(--text-muted);
    margin: 2px 0 0;
  }

  .pack-precios {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 4px;
  }

  .badge-precio {
    font-size: 12px;
    font-weight: 600;
    padding: 3px 8px;
    border-radius: 6px;
  }

  .precio-gratis {
    background: #064e3b;
    color: #a7f3d0;
  }

  .precio-pago {
    background: var(--accent-soft);
    color: var(--accent);
  }

  .badge-licencia {
    font-size: 10px;
    color: var(--text-muted);
    text-transform: capitalize;
  }

  .pack-descripcion {
    font-size: 13px;
    color: var(--text-secondary);
    line-height: 1.5;
    margin: 0;
    min-height: 38px;
  }

  /* Vista previa viva dentro de la tarjeta */
  .pack-preview-viva {
    padding: 12px;
    border: 1px solid;
    min-height: 155px;
    display: flex;
    flex-direction: column;
    justify-content: center;
  }

  .preview-card-interna {
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .preview-mini-header {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .preview-acento-dot {
    width: 7px;
    height: 7px;
    border-radius: 9999px;
  }

  .preview-h3 {
    font-size: 15px;
    margin: 0;
    font-weight: 600;
  }

  .preview-paleta {
    display: flex;
    gap: 6px;
    align-items: center;
    margin-top: 2px;
  }

  .paleta-swatch {
    width: 16px;
    height: 16px;
    border-radius: 4px;
    display: inline-block;
  }

  .preview-pie {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-top: 6px;
  }

  .preview-boton {
    font-size: 11px;
    padding: 4px 10px;
    border: 0;
    cursor: default;
    font-weight: 500;
  }

  .preview-meta {
    font-size: 11px;
  }

  /* Botones de acción */
  .tarjeta-acciones {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: auto;
    padding-top: 8px;
    border-top: 1px solid var(--border-color);
  }

  .btn-inspeccionar {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    background: transparent;
    border: 1px solid var(--border-color);
    color: var(--text-muted);
    padding: 7px 11px;
    border-radius: 7px;
    font-size: 12px;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .btn-inspeccionar:hover,
  .btn-inspeccionar.resaltado {
    background: var(--bg-subtle);
    color: var(--accent);
    border-color: var(--accent);
  }

  .btn-adquirir {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    border: 0;
    padding: 7px 12px;
    border-radius: 7px;
    font-size: 12px;
    font-weight: 550;
    cursor: pointer;
    margin-left: auto;
    transition: filter 0.15s ease;
  }

  .btn-gratis {
    background: #059669;
    color: #ffffff;
  }

  .btn-compra {
    background: var(--accent);
    color: var(--on-accent);
  }

  .btn-adquirir:hover {
    filter: brightness(1.1);
  }

  .en-biblioteca-badge {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 11px;
    color: #10b981;
    margin-left: auto;
    font-weight: 500;
  }

  .btn-usar {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    background: var(--bg-subtle);
    border: 1px solid var(--border-color);
    color: var(--text-main);
    padding: 6px 10px;
    border-radius: 6px;
    font-size: 11px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.15s ease;
  }

  .btn-usar:hover {
    background: var(--border-color);
  }

  .pack-en-uso-badge {
    font-size: 11px;
    font-weight: 600;
    color: #10b981;
  }

  /* Panel Inspector */
  .estilos-inspector {
    background: var(--bg-surface);
    border: 1px solid var(--border-color);
    border-radius: 12px;
    overflow: hidden;
  }

  .inspector-pestanas {
    display: flex;
    border-bottom: 1px solid var(--border-color);
    background: var(--bg-sidebar);
    gap: 4px;
    padding: 6px 12px 0;
    overflow-x: auto;
  }

  .inspector-pestanas button {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 10px 16px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: transparent;
    color: var(--text-muted);
    font-size: 13px;
    cursor: pointer;
    transition: color 0.15s ease;
  }

  .inspector-pestanas button.elegida {
    color: var(--accent);
    border-bottom-color: var(--accent);
    font-weight: 550;
  }

  .contador-infracciones {
    background: #ef4444;
    color: #fff;
    font-size: 10px;
    padding: 1px 6px;
    border-radius: 9999px;
    font-weight: 600;
  }

  /* Pestaña Instrucciones */
  .panel-instrucciones,
  .panel-validador,
  .panel-tokens {
    padding: 20px 24px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .instrucciones-cabecera {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 16px;
    flex-wrap: wrap;
  }

  .instrucciones-cabecera h3,
  .validador-explicacion h3 {
    font-size: 15px;
    font-weight: 600;
    color: var(--text-main);
    margin: 0;
  }

  .instrucciones-cabecera p,
  .validador-explicacion p {
    font-size: 13px;
    color: var(--text-muted);
    margin: 4px 0 0;
    line-height: 1.45;
  }

  .metricas-prompt {
    display: flex;
    align-items: center;
    gap: 12px;
    background: var(--bg-subtle);
    padding: 6px 12px;
    border-radius: 8px;
    border: 1px solid var(--border-color);
  }

  .metrica-item {
    font-size: 12px;
    color: var(--text-secondary);
  }

  .metrica-separador {
    color: var(--text-muted);
  }

  .btn-copiar {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    background: var(--bg-surface);
    border: 1px solid var(--border-color);
    color: var(--text-main);
    font-size: 12px;
    padding: 5px 10px;
    border-radius: 6px;
    cursor: pointer;
  }

  .bloque-codigo-prompt {
    background: var(--bg-code, #0b0c0e);
    border: 1px solid var(--border-color);
    border-radius: 8px;
    padding: 16px;
    color: var(--text-main);
    font-family: 'JetBrains Mono', SFMono-Regular, Menlo, monospace;
    font-size: 12.5px;
    line-height: 1.6;
    overflow-x: auto;
    white-space: pre-wrap;
    max-height: 400px;
    margin: 0;
  }

  /* Pestaña Validador */
  .validador-explicacion {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 16px;
    flex-wrap: wrap;
  }

  .validador-acciones-rapidas {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }

  .btn-secundario {
    font-size: 12px;
    padding: 6px 12px;
    border-radius: 6px;
    border: 1px solid var(--border-color);
    background: var(--bg-subtle);
    color: var(--text-secondary);
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .btn-secundario:hover {
    color: var(--text-main);
    border-color: var(--border-strong);
  }

  .btn-infraccion:hover {
    color: #ef4444;
    border-color: #ef4444;
  }

  .textarea-codigo {
    width: 100%;
    background: var(--bg-code, #0b0c0e);
    color: var(--text-main);
    border: 1px solid var(--border-color);
    border-radius: 8px;
    padding: 14px;
    font-family: 'JetBrains Mono', SFMono-Regular, Menlo, monospace;
    font-size: 12.5px;
    line-height: 1.5;
    resize: vertical;
    outline: none;
    box-sizing: border-box;
  }

  .textarea-codigo:focus {
    border-color: var(--accent);
  }

  .resultado-caja {
    padding: 16px;
    border-radius: 8px;
    border: 1px solid;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .resultado-cumple {
    background: rgba(16, 185, 129, 0.08);
    border-color: rgba(16, 185, 129, 0.3);
  }

  .resultado-falla {
    background: rgba(239, 68, 68, 0.08);
    border-color: rgba(239, 68, 68, 0.3);
  }

  .resultado-encabezado {
    display: flex;
    align-items: flex-start;
    gap: 12px;
  }

  .icono-exito {
    color: #10b981;
  }

  .icono-error {
    color: #ef4444;
  }

  .resultado-titulo {
    font-size: 15px;
    font-weight: 600;
    margin: 0;
    color: var(--text-main);
  }

  .resultado-sub {
    font-size: 13px;
    color: var(--text-muted);
    margin: 2px 0 0;
  }

  .lista-infracciones {
    margin: 0;
    padding-left: 20px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    color: #fca5a5;
    font-size: 12.5px;
    line-height: 1.4;
  }

  .num-inc {
    font-weight: 600;
    margin-right: 4px;
  }

  /* Pestaña Tokens */
  .rejilla-tokens {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 24px;
  }

  .columna-tokens h4,
  .columna-reglas h4 {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-secondary);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    margin: 0 0 10px;
  }

  .margen-arriba {
    margin-top: 18px !important;
  }

  .lista-swatches {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .item-swatch {
    display: flex;
    align-items: center;
    gap: 6px;
    background: var(--bg-subtle);
    padding: 4px 8px;
    border-radius: 6px;
    border: 1px solid var(--border-color);
  }

  .swatch-muestra {
    width: 14px;
    height: 14px;
    border-radius: 3px;
  }

  .swatch-hex {
    font-size: 11px;
    color: var(--text-muted);
    font-family: monospace;
  }

  .lista-detalle,
  .lista-reglas-verificables,
  .lista-reglas-evitar {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
    font-size: 13px;
    color: var(--text-secondary);
  }

  .lista-reglas-verificables li,
  .lista-reglas-evitar li {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    line-height: 1.4;
  }

  :global(.icono-regla) {
    color: #10b981;
    flex-shrink: 0;
    margin-top: 2px;
  }

  :global(.icono-evitar) {
    color: #f59e0b;
    flex-shrink: 0;
    margin-top: 2px;
  }

  /* Pestaña Compilador .sp */
  .panel-compilador {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .compilador-explicacion {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 16px;
    flex-wrap: wrap;
  }

  .compilador-acciones-rapidas {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    align-items: center;
  }

  .btn-primario-accion {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    background: var(--accent);
    color: var(--accent-contrast, #ffffff);
    border: none;
    font-size: 13px;
    font-weight: 500;
    padding: 7px 14px;
    border-radius: 6px;
    cursor: pointer;
    transition: opacity 150ms;
  }

  .btn-primario-accion:hover {
    opacity: 0.9;
  }

  .compilador-grid-area {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 16px;
    align-items: stretch;
  }

  @media (max-width: 1024px) {
    .compilador-grid-area {
      grid-template-columns: 1fr;
    }
  }

  .compilador-editor-col,
  .compilador-salida-col {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .editor-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .editor-label {
    font-size: 13px;
    font-weight: 500;
    color: var(--text-main);
  }

  .editor-meta {
    font-size: 12px;
    color: var(--text-muted);
  }

  .caja-error-compilador {
    display: flex;
    gap: 12px;
    padding: 16px;
    background: rgba(239, 68, 68, 0.1);
    border: 1px solid rgba(239, 68, 68, 0.3);
    border-radius: 8px;
    color: #ef4444;
  }

  .caja-error-compilador .error-icono {
    flex-shrink: 0;
    margin-top: 2px;
  }

  .caja-error-compilador h4 {
    margin: 0 0 4px;
    font-size: 14px;
    font-weight: 600;
  }

  .caja-error-compilador .error-mensaje {
    margin: 0 0 8px;
    font-size: 13px;
    font-family: 'JetBrains Mono', monospace;
    white-space: pre-wrap;
    line-height: 1.4;
  }

  .caja-error-compilador .error-ayuda {
    margin: 0;
    font-size: 12px;
    color: var(--text-muted);
  }

  .salida-compilada-wrapper {
    display: flex;
    flex-direction: column;
    gap: 12px;
    height: 100%;
  }

  .salida-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }

  .badges-resultado {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .badge-veredicto {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 12px;
    font-weight: 500;
    padding: 4px 8px;
    border-radius: 6px;
  }

  .badge-veredicto.cumple {
    background: rgba(16, 185, 129, 0.15);
    color: #10b981;
    border: 1px solid rgba(16, 185, 129, 0.3);
  }

  .badge-veredicto.falla {
    background: rgba(239, 68, 68, 0.15);
    color: #ef4444;
    border: 1px solid rgba(239, 68, 68, 0.3);
  }

  .badge-ahorro {
    font-size: 11.5px;
    color: var(--text-muted);
    background: var(--bg-surface);
    border: 1px solid var(--border-color);
    padding: 4px 8px;
    border-radius: 6px;
  }

  .subpestanas-salida {
    display: inline-flex;
    background: var(--bg-surface);
    border: 1px solid var(--border-color);
    border-radius: 6px;
    padding: 2px;
    gap: 2px;
  }

  .subpestanas-salida button {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 4px 8px;
    font-size: 11.5px;
    background: transparent;
    border: none;
    color: var(--text-muted);
    border-radius: 4px;
    cursor: pointer;
  }

  .subpestanas-salida button.elegida {
    background: var(--bg-code, #14151a);
    color: var(--text-main);
    font-weight: 500;
  }

  .infracciones-compilador {
    background: rgba(245, 158, 11, 0.1);
    border: 1px solid rgba(245, 158, 11, 0.3);
    border-radius: 6px;
    padding: 8px 12px;
    font-size: 12px;
    color: #f59e0b;
  }

  .infracciones-compilador ul {
    margin: 0;
    padding-left: 16px;
  }

  .contenido-salida-pestana {
    flex: 1;
    min-height: 380px;
  }

  .iframe-preview-compilador {
    width: 100%;
    height: 100%;
    min-height: 400px;
    border: 1px solid var(--border-color);
    border-radius: 8px;
    background: #ffffff;
  }

  .bloque-codigo-salida {
    background: var(--bg-code, #0b0c0e);
    border: 1px solid var(--border-color);
    border-radius: 8px;
    padding: 14px;
    color: var(--text-main);
    font-family: 'JetBrains Mono', SFMono-Regular, Menlo, monospace;
    font-size: 12px;
    line-height: 1.5;
    overflow: auto;
    max-height: 420px;
    margin: 0;
    white-space: pre-wrap;
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    padding: 0;
    margin: -1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    white-space: nowrap;
    border-width: 0;
  }

  @keyframes aparecer {
    from {
      opacity: 0;
      transform: translateY(-4px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .tarjeta-pack,
    .btn-inspeccionar,
    .botones-segmentados button,
    .btn-adquirir,
    .notificacion-flotante {
      transition: none !important;
      animation: none !important;
    }
  }

  @media (max-width: 900px) {
    .estilos-contenedor {
      padding: 16px;
    }
    .rejilla-tokens {
      grid-template-columns: 1fr;
    }
  }
</style>
