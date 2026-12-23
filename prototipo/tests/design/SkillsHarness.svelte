<script lang="ts">
  import '@fontsource/barlow-condensed/600.css';
  import '@fontsource/barlow-condensed/700.css';
  import '@fontsource/dm-sans/400.css';
  import '@fontsource/dm-sans/500.css';
  import '@fontsource/dm-sans/600.css';
  import '@fontsource/dm-sans/700.css';
  import '../../src/app.css';
  import { iniciarAccesibilidad } from '../../src/lib/estado/accesibilidad.svelte';
  import { authFde } from '../../src/lib/estado/authEscritorio.svelte';
  import { nav, proyectos, tareasUI } from '../../src/lib/estado';
  import { usarNavegacion } from '../../src/lib/estado/navegacion.svelte';
  import { tick } from 'svelte';
  import Principal from '../../src/lib/shell/Principal.svelte';
  import type { Proyecto } from '../../src/lib/tipos';

  const consulta = new URLSearchParams(location.search);
  const estado = consulta.get('estado') ?? 'portada';
  const zona = consulta.get('zona');
  const ahora = Math.floor(Date.UTC(2026, 11, 20, 18, 0, 0) / 1000);
  const sha = 'a1b2c3d4e5f60718293a4b5c6d7e8f90123456789abcdef0123456789abcdef0';
  const commit = '9f8e7d6c5b4a3210fedcba9876543210abcdef01';

  const elementosCatalogo = [
    {
      id: 'skills/frontend-design',
      tipo: 'skills',
      name: 'frontend-design',
      path: 'skills/creative/frontend-design',
      category: 'creative',
      resumenEs: 'Guía para diseñar interfaces de escritorio y web claras, sin relleno ni cajas innecesarias.',
      grupo: 'diseno',
      descriptionCorta: 'Create distinctive, production-grade interfaces with clear visual hierarchy.',
      author: 'Anthropic',
      license: 'MIT',
      downloads: 18420,
      skillspector: { score: 96, severity: 'low', recommendation: 'SAFE', issueCount: 0 },
      politica: 'instalable',
      archivosCantidad: 2,
      bytesTotales: 6420,
    },
    {
      id: 'skills/code-review',
      tipo: 'skills',
      name: 'code-review',
      path: 'skills/quality/code-review',
      category: 'quality',
      resumenEs: 'Revisa cambios de código buscando errores reales, regresiones y casos borde.',
      grupo: 'calidad',
      descriptionCorta: 'Review diffs systematically for bugs, regressions, and edge cases.',
      author: 'Quimera Team',
      license: 'MIT',
      downloads: 12350,
      skillspector: { score: 94, severity: 'low', recommendation: 'SAFE', issueCount: 0 },
      politica: 'instalable',
      archivosCantidad: 1,
      bytesTotales: 4120,
    },
    {
      id: 'agents/security-auditor',
      tipo: 'agents',
      name: 'security-auditor',
      path: 'agents/security/security-auditor',
      category: 'security',
      resumenEs: 'Agente especializado en auditar permisos, entradas y posibles fugas de datos.',
      grupo: 'seguridad',
      descriptionCorta: 'Audit codebases for injection risks, permission gaps, and secret exposure.',
      author: 'OWASP Labs',
      license: 'Apache-2.0',
      downloads: 8910,
      skillspector: { score: 78, severity: 'medium', recommendation: 'CAUTION', issueCount: 2, hallazgos: [{ titulo: 'Ejecuta búsqueda recursiva', detalle: 'Lee rutas del proyecto para buscar patrones de secretos.' }, { titulo: 'Sugiere comandos de verificación', detalle: 'Incluye ejemplos con herramientas de CLI.' }] },
      politica: 'instalable_con_aviso',
      archivosCantidad: 1,
      bytesTotales: 5280,
    },
    {
      id: 'mcps/postgres-readonly',
      tipo: 'mcps',
      name: 'postgres-readonly',
      path: 'mcps/database/postgres-readonly',
      category: 'database',
      resumenEs: 'Servidor MCP de solo lectura para inspeccionar esquemas y consultas de PostgreSQL.',
      grupo: 'datos',
      descriptionCorta: 'Read-only MCP server for inspecting PostgreSQL schemas and running SELECT queries.',
      author: 'Community',
      license: 'MIT',
      downloads: 6430,
      skillspector: { score: 82, severity: 'medium', recommendation: 'CAUTION', issueCount: 1, hallazgos: [{ titulo: 'Conexión de red a base de datos', detalle: 'Requiere URL de conexión PostgreSQL.' }] },
      politica: 'reforzado',
      archivosCantidad: 2,
      bytesTotales: 3890,
    },
  ];

  const instalados = estado === 'vacio' ? [] : [
    {
      id: 'skills/frontend-design',
      tipo: 'skills',
      name: 'frontend-design',
      path: 'skills/creative/frontend-design',
      category: 'creative',
      description: 'Guía para diseñar interfaces de escritorio y web claras, sin relleno ni cajas innecesarias.',
      author: 'Anthropic',
      repo: 'anthropics/skills',
      version: '1.2.0',
      license: 'MIT',
      skillspector: { score: 96, severity: 'low', recommendation: 'SAFE', issueCount: 0 },
      fuenteRepo: 'davila7/claude-code-templates',
      commitSha: commit,
      commitFecha: '2026-12-18T10:00:00Z',
      sha256Total: sha,
      bytesTotales: 6420,
      instaladoEn: ahora - 86400 * 5,
      actualizadoEn: ahora - 86400 * 2,
      archivos: [
        { nombre: 'SKILL.md', rutaRelativa: 'SKILL.md', rutaRepo: 'skills/creative/frontend-design/SKILL.md', sha256: sha, bytes: 4200 },
        { nombre: 'checklist.md', rutaRelativa: 'checklist.md', rutaRepo: 'skills/creative/frontend-design/checklist.md', sha256: sha, bytes: 2220 },
      ],
    },
    {
      id: 'skills/code-review',
      tipo: 'skills',
      name: 'code-review',
      path: 'skills/quality/code-review',
      category: 'quality',
      description: 'Revisa cambios de código buscando errores reales, regresiones y casos borde.',
      author: 'Quimera Team',
      repo: 'quimera/skills',
      version: '2.0.1',
      license: 'MIT',
      skillspector: { score: 94, severity: 'low', recommendation: 'SAFE', issueCount: 0 },
      fuenteRepo: 'davila7/claude-code-templates',
      commitSha: commit,
      commitFecha: '2026-12-15T10:00:00Z',
      sha256Total: sha,
      bytesTotales: 4120,
      instaladoEn: ahora - 86400 * 10,
      actualizadoEn: ahora - 86400 * 4,
      archivos: [
        { nombre: 'SKILL.md', rutaRelativa: 'SKILL.md', rutaRepo: 'skills/quality/code-review/SKILL.md', sha256: sha, bytes: 4120 },
      ],
    },
  ];

  const compatibilidadAgentes = [
    { id: 'claude', nombre: 'Claude', estado: 'compatible_aislado', aplicaMcp: true, aplicaGuiasTexto: false, motivo: 'Solo implementador dentro del aislamiento.' },
    { id: 'codex', nombre: 'Codex', estado: 'no_seguro_mcp', aplicaMcp: false, aplicaGuiasTexto: false, motivo: 'MCPs bloqueados por seguridad.' },
    { id: 'gravity', nombre: 'Gravity', estado: 'no_seguro_mcp', aplicaMcp: false, aplicaGuiasTexto: false, motivo: 'MCPs bloqueados por seguridad.' },
  ];

  const analisisMcp = {
    tieneContenidoActivable: true,
    motivoNoActivable: null,
    ejecuciones: [
      { servidor: 'postgres-readonly', comando: 'npx', args: ['-y', '@example/mcp-postgres'], archivoOrigen: 'mcp.json', aviso: 'Descarga y ejecuta un paquete externo al iniciar.' },
    ],
    conexiones: [
      { destino: 'registry.npmjs.org', protocolo: 'HTTPS', motivo: 'Descarga del servidor MCP.' },
      { destino: 'db.ejemplo.local:5432', protocolo: 'TCP', motivo: 'Consulta de solo lectura a la base de datos.' },
    ],
    variablesEntorno: ['DATABASE_URL'],
    servidoresMcp: [{ nombre: 'postgres-readonly', archivoOrigen: 'mcp.json', transporte: 'stdio', comando: 'npx', args: ['-y', '@example/mcp-postgres'], url: null, hostsConectados: ['registry.npmjs.org', 'db.ejemplo.local:5432'], variablesEntorno: ['DATABASE_URL'], cabeceras: [], riesgos: [], permitidoActivar: true, motivoBloqueo: null }],
    componentesBloqueados: [],
    archivosBloqueados: [],
    archivosGuiasSeguras: [],
    avisos: [],
    compatibilidadAgentes,
  };

  const reforzados = estado === 'vacio' ? [] : [
    {
      id: 'mcps/postgres-readonly',
      tipo: 'mcps',
      name: 'postgres-readonly',
      path: 'mcps/database/postgres-readonly',
      category: 'database',
      description: 'Servidor MCP de solo lectura para inspeccionar esquemas y consultas de PostgreSQL.',
      author: 'Community',
      repo: 'example/mcp-postgres',
      version: '0.9.4',
      license: 'MIT',
      skillspector: { score: 82, severity: 'medium', recommendation: 'CAUTION', issueCount: 1 },
      fuenteRepo: 'davila7/claude-code-templates',
      commitSha: commit,
      commitFecha: '2026-12-10T10:00:00Z',
      sha256Total: sha,
      bytesTotales: 3890,
      instaladoEn: ahora - 86400 * 6,
      actualizadoEn: ahora - 86400 * 3,
      activadoEn: null,
      activo: false,
      dobleConfirmacion: false,
      analisis: analisisMcp,
      archivos: [
        { nombre: 'mcp.json', rutaRelativa: 'mcp.json', rutaRepo: 'mcps/database/postgres-readonly/mcp.json', sha256: sha, bytes: 1240 },
        { nombre: 'README.md', rutaRelativa: 'README.md', rutaRepo: 'mcps/database/postgres-readonly/README.md', sha256: sha, bytes: 2650 },
      ],
    },
  ];

  const estadoUsoAgentes = {
    version: 1,
    proyectoId: 'equipo',
    activo: instalados.length > 0,
    totalActivos: instalados.length,
    conteos: { skills: instalados.length },
    totalArchivosAportados: instalados.reduce((s, el) => s + el.archivos.length, 0),
    carpetaAportes: '.quimera/aportes',
    bytesContexto: 10540,
    limiteContexto: 65536,
    pendientePruebaReal: false,
    reforzadosActivos: 0,
    servidoresMcpActivos: 0,
    problemasIntegridad: [],
    reglas: ['Las skills aprobadas se copian en solo lectura al iniciar la tarea.'],
    agentesSoportados: [
      { id: 'claude', nombre: 'Claude', estado: 'simulado_verificado', entrega: 'Copia verificada en carpeta de aportes.', restricciones: 'Solo implementador.', notaReal: '' },
      { id: 'codex', nombre: 'Codex', estado: 'simulado_verificado', entrega: 'Copia verificada en carpeta de aportes.', restricciones: 'Solo implementador.', notaReal: '' },
      { id: 'gravity', nombre: 'Gravity', estado: 'simulado_verificado', entrega: 'Copia verificada en carpeta de aportes.', restricciones: 'Solo implementador.', notaReal: '' },
    ],
    elementos: instalados.map(el => ({
      id: el.id,
      name: el.name,
      tipo: el.tipo,
      integro: true,
      commitSha: el.commitSha,
      sha256Total: el.sha256Total,
      camposIgnorados: [],
      rutasAportes: el.archivos.map(a => `.quimera/aportes/${el.name}/${a.rutaRelativa}`),
    })),
  };

  iniciarAccesibilidad();
  authFde.usuario = { id: 'ensayo', correo: 'prueba@quimera.local', nombre: 'Osarii', github: 'osarii', nombreGithub: 'Osarii', esFde: true } as typeof authFde.usuario;
  proyectos.lista = [
    {
      id: 'vigilia', nombre: 'Vigilia de libros', iniciales: 'V', color: 'var(--txt)', estado: 'ok',
      estadoTexto: '', subtitulo: '', x: 0, y: 0, resumen: { texto: '', pasos: 0, filas: [] },
      etapas: [], tareas: [], dispositivo: '', repo: '/ejemplos/apps/vigilia',
    } as Proyecto,
  ];
  proyectos.cargado = true;
  nav.proyecto = 'vigilia';
  tareasUI.objetivos = [];
  tareasUI.cargado = true;

  Object.assign(window, {
    responderEnsayoSkills(comando: string, args?: { accion?: string; datos?: Record<string, unknown> }) {
      if (comando === 'agentes_registro') return [];
      if (['api_keys_listar', 'cuentas_agente_listar'].includes(comando)) return [];
      if (comando === 'objetivos') return args?.accion === 'listar_si_cambio' ? { version: '1', objetivos: [] } : [];
      if (comando !== 'biblioteca') return null;

      const accion = args?.accion ?? '';
      const datos = args?.datos ?? {};

      if (['aprobar_instalacion', 'aprobar_reforzado', 'activar_reforzado'].includes(accion)) {
        if (zona === 'ocupado') return new Promise(() => {});
        if (zona === 'error') throw new Error('No se pudo guardar el cambio en el ensayo.');
      }

      if (estado === 'error' && ['listar_instalados', 'listar_reforzados', 'buscar', 'ranking'].includes(accion)) {
        throw new Error('No se pudo conectar con el servicio local de biblioteca.');
      }

      if (accion === 'listar_instalados') {
        return {
          version: 1,
          proyectoId: String(datos.proyectoId ?? 'equipo'),
          proyectoNombre: 'todo Quimera',
          ubicacion: '/ejemplos/.quimera/skills',
          total: instalados.length,
          conteos: { skills: instalados.length },
          elementos: instalados,
          revisiones: [],
        };
      }
      if (accion === 'detalle_instalado') {
        const el = instalados.find(x => x.id === datos.id) ?? instalados[0];
        return {
          version: 1,
          proyectoId: String(datos.proyectoId ?? 'equipo'),
          proyectoNombre: 'todo Quimera',
          ubicacion: '/ejemplos/.quimera/skills',
          elemento: el,
          archivos: el.archivos.map(a => ({ ...a, contenido: `# ${el.name}\n\nInstrucciones de muestra para ${a.nombre}.`, integro: true })),
        };
      }
      if (accion === 'listar_reforzados') {
        return {
          version: 1,
          proyectoId: String(datos.proyectoId ?? 'vigilia'),
          proyectoNombre: 'Vigilia de libros',
          ubicacion: '/ejemplos/.quimera/reforzados',
          total: estado === 'aprobacion-reforzada' ? 0 : reforzados.length,
          totalActivos: 0,
          conteos: { mcps: estado === 'aprobacion-reforzada' ? 0 : reforzados.length },
          compatibilidadAgentes,
          elementos: estado === 'aprobacion-reforzada' ? [] : reforzados,
        };
      }
      if (accion === 'detalle_reforzado') {
        const el = reforzados[0];
        return {
          version: 1,
          proyectoId: String(datos.proyectoId ?? 'vigilia'),
          proyectoNombre: 'Vigilia de libros',
          ubicacion: '/ejemplos/.quimera/reforzados',
          elemento: el,
          archivos: el.archivos.map(a => ({ ...a, contenido: `{\n  "server": "postgres-readonly",\n  "mode": "read-only"\n}`, integro: true })),
        };
      }
      if (accion === 'estado_agentes') return estadoUsoAgentes;
      if (accion === 'skills_marcadas') return { marcadas: [], siempre: [] };
      if (accion === 'detectar_skills_locales') {
        return {
          proyectoId: datos.proyectoId ?? 'vigilia',
          agentes: ['Claude', 'Codex'],
          skills: estado === 'vacio' ? [] : [
            { name: 'estilo-quimera', description: 'Guía visual del escritorio de Quimera.', origenes: ['.claude/skills'], sha256Total: sha, bytesTotales: 8420, conflicto: false },
          ],
          activas: [],
          problemas: [],
          seguridad: { archivosTexto: [], revisiones: [] },
        };
      }
      if (accion === 'buscar') {
        const items = estado === 'vacio' ? [] : elementosCatalogo;
        return {
          version: 1,
          fuente: 'aitmpl.com',
          actualizadoEn: ahora - 3600,
          desdeCache: true,
          aviso: '',
          totalCatalogo: items.length,
          totalFiltrados: items.length,
          pagina: 1,
          totalPaginas: 1,
          limite: 48,
          conteos: { skills: 2, agents: 1, mcps: 1 },
          categorias: ['creative', 'quality', 'security', 'database'],
          conteosGrupo: { diseno: 1, calidad: 1, seguridad: 1, datos: 1 },
          bloqueadas: 0,
          items,
        };
      }
      if (accion === 'empresas' || accion === 'empresa_detalle') {
        if (estado === 'empresas-error') return null;
        const empresa = {
          slug: 'anthropic', name: 'Anthropic', description: 'Herramientas y guías para agentes.',
          website: 'https://www.anthropic.com', github: 'anthropics', githubUrl: 'https://github.com/anthropics',
          official: true, origen: 'oficial', installs: 18420, counts: { skills: 1 },
          totalComponentes: 1, componentesDeclarados: 1, componentesResueltos: 1,
          estadoComponentes: 'completos', lastAdded: '2026-12-19',
        };
        const fuente = { version: 1, fuente: 'aitmpl.com', fechaDato: '2026-12-20', actualizadoEn: ahora, desdeCache: true, aviso: '', alcanceCifras: 'Instalaciones registradas por el catálogo.' };
        if (accion === 'empresa_detalle') {
          return { ...fuente, empresa, componentesDeclarados: [elementosCatalogo[0].id], componentes: [elementosCatalogo[0]], componentesNoResueltos: [], bloqueadas: 0 };
        }
        return { ...fuente, origen: datos.origen ?? 'todas', orden: datos.orden ?? 'instalaciones', totalEmpresas: 1, totalOficiales: 1, totalComunidad: 0, totalFiltradas: 1, items: [empresa] };
      }
      if (accion === 'github_buscar') {
        if (estado === 'github-error') return null;
        return {
          fecha: ahora * 1000, cache: true, parcial: false, aviso: '',
          repos: [
            { nombre: 'skills', autor: 'anthropics', descripcion: 'Guías y ejemplos para agentes.', estrellas: 4820, licencia: 'MIT', creado: '2026-01-10', actualizado: '2026-12-19' },
          ],
        };
      }
      if (accion === 'ranking') {
        const items = estado === 'vacio' ? [] : elementosCatalogo.map((el, idx) => ({
          posicion: idx + 1,
          catalogoId: el.id,
          idFuente: el.id,
          tipo: el.tipo,
          name: el.name,
          category: el.category,
          resumenEs: el.resumenEs,
          grupo: el.grupo,
          path: el.path,
          downloadsToday: 120 - idx * 20,
          downloadsWeek: 840 - idx * 140,
          downloadsMonth: 3200 - idx * 500,
          downloadsTotal: el.downloads,
          installersWeek: 340 - idx * 60,
          installersPrevWeek: 280 - idx * 50,
          deltaInstaladores: 60 - idx * 10,
          crecimientoPorcentaje: 21,
          author: el.author,
          license: el.license,
          skillspector: el.skillspector,
          politica: el.politica,
          disponibleEnCatalogo: true,
        }));
        return {
          version: 1,
          lista: String(datos.lista ?? 'instalados'),
          tipo: String(datos.tipo ?? 'todos'),
          fuente: 'aitmpl.com',
          fechaDato: '2026-12-20',
          actualizadoEn: ahora - 1800,
          desdeCache: true,
          aviso: '',
          alcanceCifras: 'Descargas registradas por la fuente del catálogo.',
          total: items.length,
          limite: 25,
          tiposDisponibles: ['skills', 'agents', 'mcps'],
          bloqueadas: 0,
          items,
        };
      }
      if (accion === 'detalle') {
        const el = elementosCatalogo.find(x => x.id === datos.id) ?? elementosCatalogo[0];
        return {
          versionDatos: 1,
          id: el.id,
          tipo: el.tipo,
          name: el.name,
          path: el.path,
          category: el.category,
          resumenEs: el.resumenEs,
          grupo: el.grupo,
          description: el.descriptionCorta,
          author: el.author,
          repo: 'davila7/claude-code-templates',
          repoGithub: ['davila7', 'claude-code-templates'],
          version: '1.2.0',
          license: el.license,
          keywords: ['ui', 'desktop', 'design'],
          downloads: el.downloads,
          references: [],
          skillspector: el.skillspector,
          installCommand: null,
          contains: null,
          source: null,
          politica: el.politica,
          archivos: [
            { nombre: 'SKILL.md', rutaRepo: `${el.path}/SKILL.md`, candidatosRepo: [], principal: true },
            { nombre: 'checklist.md', rutaRepo: `${el.path}/checklist.md`, candidatosRepo: [], principal: false },
          ],
          bytesTotales: el.bytesTotales,
        };
      }
      if (accion === 'archivo') {
        return {
          version: 1,
          id: String(datos.id),
          rutaRepo: String(datos.rutaRepo ?? 'SKILL.md'),
          nombre: String(datos.rutaRepo ?? 'SKILL.md').split('/').pop() ?? 'SKILL.md',
          fuente: 'davila7/claude-code-templates',
          actualizadoEn: ahora - 600,
          sha256: sha,
          bytes: 4200,
          contenido: '# Guía de diseño\n\nUsá un foco por pantalla, sin cajas ni bordes que brillen.\nRespetá contraste y tipografía mínima de 13 px.',
          desdeCache: true,
          aviso: '',
        };
      }
      if (accion === 'preparar_reforzado') {
        const el = reforzados[0];
        return {
          ...el,
          version: 1,
          propuestaId: 'prop-reforzada',
          proyectoId: String(datos.proyectoId ?? 'vigilia'),
          proyectoNombre: 'Vigilia de libros',
          elementoId: el.id,
          versionElemento: el.version,
          requiereConfirmarPrecaucion: true,
          creadaEn: ahora,
          esActualizacion: estado === 'actualizacion-reforzada',
          hayCambios: true,
          commitAnterior: 'b'.repeat(40),
          sha256Anterior: 'b'.repeat(64),
          archivosEliminados: estado === 'actualizacion-reforzada' ? ['config-anterior.json'] : [],
          archivos: el.archivos.map(a => ({ ...a, contenido: 'Configuración de solo lectura', estadoCambio: 'modificado' })),
        };
      }
      if (accion === 'preparar_instalacion') {
        const el = elementosCatalogo.find(item => item.id === datos.id) ?? elementosCatalogo[2];
        const actualiza = estado === 'actualizacion' || estado === 'sin-cambios';
        const archivos = actualiza
          ? instalados[0].archivos.map(a => ({ ...a, contenido: '# Guía de diseño\n\nUsá un foco por pantalla.', estadoCambio: estado === 'sin-cambios' ? 'sin_cambios' : 'modificado' }))
          : [
            { nombre: 'AGENT.md', rutaRelativa: 'AGENT.md', rutaRepo: 'agents/security/security-auditor/AGENT.md', sha256: sha, bytes: 3200, contenido: '# Security Auditor\n\nRevisá permisos y validaciones antes de aprobar cambios.', estadoCambio: 'nuevo' },
            { nombre: 'rules.md', rutaRelativa: 'rules.md', rutaRepo: 'agents/security/security-auditor/rules.md', sha256: sha, bytes: 2080, contenido: '# Reglas\n\nNo imprimas secretos ni tokens en los reportes.', estadoCambio: 'nuevo' },
          ];
        return {
          version: 1,
          propuestaId: 'prop-1',
          proyectoId: 'equipo',
          proyectoNombre: 'todo Quimera',
          elementoId: el.id,
          tipo: el.tipo,
          name: el.name,
          path: el.path,
          category: el.category,
          description: el.descriptionCorta,
          author: el.author,
          repo: 'davila7/claude-code-templates',
          versionElemento: '1.0.0',
          license: el.license,
          skillspector: el.skillspector,
          requiereConfirmarPrecaucion: el.skillspector.recommendation === 'CAUTION',
          fuenteRepo: 'davila7/claude-code-templates',
          commitSha: commit,
          commitFecha: '2026-12-19T08:00:00Z',
          sha256Total: sha,
          bytesTotales: archivos.reduce((total, a) => total + a.bytes, 0),
          creadaEn: ahora,
          esActualizacion: actualiza,
          hayCambios: estado !== 'sin-cambios',
          commitAnterior: actualiza ? (estado === 'sin-cambios' ? commit : 'b'.repeat(40)) : null,
          sha256Anterior: actualiza ? (estado === 'sin-cambios' ? sha : 'b'.repeat(64)) : null,
          archivos,
          archivosEliminados: estado === 'actualizacion' ? ['guia-anterior.md'] : [],
        };
      }
      return null;
    },
  });

  usarNavegacion().irSeccion('skills');

  function prepararEstado(nodo: HTMLElement) {
    const desplazar = zona ? window.setTimeout(async () => {
      if (zona === 'ultima-pestana') {
        const primera = nodo.querySelector<HTMLButtonElement>('[role="tab"]');
        primera?.focus();
        primera?.dispatchEvent(new KeyboardEvent('keydown', { key: 'End', bubbles: true }));
      } else if (zona === 'ranking') {
        const titulo = [...nodo.querySelectorAll('h2, h3')].find(el => el.textContent?.includes('Lo más usado'));
        titulo?.scrollIntoView({ block: 'start' });
      } else if (zona === 'archivos' || zona === 'tecnico') {
        const titulo = zona === 'archivos' ? 'Archivos' : 'Datos técnicos';
        const resumen = [...nodo.querySelectorAll('aside details > summary')]
          .find(el => el.getClientRects().length && el.textContent?.includes(titulo));
        if (!(resumen instanceof HTMLElement)) return;
        if (resumen.parentElement instanceof HTMLDetailsElement && !resumen.parentElement.open) {
          resumen.click();
          await tick();
        }
        resumen.scrollIntoView({ block: 'start' });
      } else {
        const modal = nodo.querySelector('dialog[open]');
        if (!modal) return;
        const enviar = zona === 'ocupado' || zona === 'error';
        const confirmarTodo = zona === 'listo' || enviar;
        if (['precaucion', 'riesgos', 'texto'].includes(zona) || confirmarTodo) {
          for (const archivo of modal.querySelectorAll<HTMLButtonElement>('button.item-archivo')) archivo.click();
          await tick();
          const casillas = [...modal.querySelectorAll<HTMLInputElement>('input[type="checkbox"]')];
          const marcar = confirmarTodo || zona === 'texto'
            ? casillas
            : zona === 'riesgos' ? casillas.slice(0, 1) : [];
          for (const casilla of marcar) if (!casilla.checked) casilla.click();
          if (confirmarTodo) {
            const campo = modal.querySelector<HTMLInputElement>('#campo-confirmar-activar');
            if (campo) {
              campo.value = 'ACTIVAR';
              campo.dispatchEvent(new Event('input', { bubbles: true }));
            }
          }
          await tick();
          if (enviar) {
            const boton = [...modal.querySelectorAll<HTMLButtonElement>('footer button')].at(-1);
            boton?.click();
            if (zona === 'error') await new Promise(resolve => window.setTimeout(resolve, 150));
            await tick();
          }
        }
        const contenido = modal.querySelector('.contenido');
        if (zona === 'metadatos') {
          modal.querySelector('.ficha')?.scrollIntoView({ block: 'start' });
        } else if (contenido) {
          contenido.scrollTop = contenido.scrollHeight;
        }
      }
    }, 4500) : undefined;
    const mapa: Record<string, string> = {
      catalogo: 'Catálogo',
      instalados: 'Instaladas',
      reforzados: 'MCPs y plugins',
      rankings: 'Rankings',
      empresas: 'Por empresa',
      'empresas-error': 'Por empresa',
      'detalle-empresa': 'Por empresa',
      github: 'GitHub',
      'github-error': 'GitHub',
      locales: 'Locales',
      detalle: 'Catálogo',
      'detalle-instalado': 'Instaladas',
      'detalle-reforzado': 'MCPs y plugins',
      aprobacion: 'Catálogo',
      actualizacion: 'Instaladas',
      'sin-cambios': 'Instaladas',
      'aprobacion-reforzada': 'Catálogo',
      'actualizacion-reforzada': 'MCPs y plugins',
      activacion: 'MCPs y plugins',
      'activacion-2': 'MCPs y plugins',
    };
    const objetivo = mapa[estado];
    if (!objetivo) return { destroy: () => window.clearTimeout(desplazar) };
    const nombres: Record<string, string> = {
      detalle: 'frontend-design',
      'detalle-empresa': 'Anthropic',
      'detalle-instalado': 'frontend-design',
      'detalle-reforzado': 'postgres-readonly',
      aprobacion: 'security-auditor',
      actualizacion: 'frontend-design',
      'sin-cambios': 'frontend-design',
      'aprobacion-reforzada': 'postgres-readonly',
      'actualizacion-reforzada': 'postgres-readonly',
      activacion: 'postgres-readonly',
      'activacion-2': 'postgres-readonly',
    };
    const acciones: Record<string, string> = {
      aprobacion: 'Revisar e instalar',
      actualizacion: 'Buscar actualización',
      'sin-cambios': 'Buscar actualización',
      'aprobacion-reforzada': 'Revisar con aprobación reforzada',
      'actualizacion-reforzada': 'Actualizar',
      activacion: 'Activar (2.ª confirmación)',
      'activacion-2': 'Activar (2.ª confirmación)',
    };
    let hechoTab = false;
    let hechoDetalle = false;
    let hechoModal = false;
    const observador = new MutationObserver(() => {
      if (!hechoTab) {
        const tab = [...nodo.querySelectorAll<HTMLButtonElement>('[role="tab"]')].find(t => t.textContent?.includes(objetivo));
        if (!tab) return;
        hechoTab = true;
        tab.click();
      }
      if (!nombres[estado]) {
        observador.disconnect();
        return;
      }
      if (!hechoDetalle) {
        const fila = [...nodo.querySelectorAll<HTMLButtonElement>('button[data-fila], button.item-principal')]
          .find(f => f.getClientRects().length && f.textContent?.includes(nombres[estado]));
        if (!fila) return;
        hechoDetalle = true;
        fila.click();
      }
      if (!acciones[estado]) {
        observador.disconnect();
        return;
      }
      if (!hechoModal) {
        const btn = [...nodo.querySelectorAll<HTMLButtonElement>('aside button')]
          .find(b => b.getClientRects().length && !b.disabled && b.textContent?.includes(acciones[estado]));
        if (!btn) return;
        hechoModal = true;
        btn.click();
      }
      if (estado !== 'activacion-2') {
        observador.disconnect();
      } else {
        const modal = nodo.querySelector('dialog[open]');
        if (!modal) return;
        const casillas = [...modal.querySelectorAll<HTMLInputElement>('input[type="checkbox"]')];
        if (casillas.length !== 2) return;
        for (const casilla of casillas) if (!casilla.checked) casilla.click();
        const continuar = [...modal.querySelectorAll<HTMLButtonElement>('button')]
          .find(b => !b.disabled && b.textContent?.includes('Continuar a 2.ª confirmación'));
        if (continuar) {
          continuar.click();
          observador.disconnect();
        }
      }
    });

    observador.observe(nodo, { subtree: true, childList: true, attributes: true });
    return { destroy: () => { observador.disconnect(); window.clearTimeout(desplazar); } };
  }
</script>

<div class="app-shell" use:prepararEstado><Principal /></div>

<style>
  .app-shell { display: flex; height: 100dvh; overflow: hidden; }
</style>
