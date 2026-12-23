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
  import { proyectos, tareasUI } from '../../src/lib/estado';
  import { abrirTerminal } from '../../src/lib/shell/accionesSeccion';
  import { terminalesUI } from '../../src/lib/modulos/terminal/estado.svelte';
  import Principal from '../../src/lib/shell/Principal.svelte';
  import type { Proyecto } from '../../src/lib/tipos';
  import type { Channel } from '@tauri-apps/api/core';
  import type { SalidaTerminal } from '../../src/lib/modulos/terminal/servicio';

  const estado = new URLSearchParams(location.search).get('estado') ?? 'vacio';
  iniciarAccesibilidad();
  authFde.usuario = { id:'ensayo', correo:'prueba@quimera.local', nombre:'Osarii', github:'osarii', nombreGithub:'Osarii', esFde:true } as typeof authFde.usuario;
  proyectos.lista = ['Vigilia de libros', 'Agenda de partidos', 'Mapa de senderos', 'Cuentas de la casa'].map((nombre, i): Proyecto => ({
    id: String(i), nombre, iniciales:nombre[0], color:'var(--txt)', estado:'ok', estadoTexto:'', subtitulo:'',
    x:0, y:0, resumen:{ texto:'', pasos:0, filas:[] }, etapas:[], tareas:[], dispositivo:'', repo:'/ejemplos/proyectos/' + nombre.toLowerCase().replaceAll(' ', '-'),
  }));
  proyectos.cargado = true;
  tareasUI.cargado = true;
  let numero = 0;
  Object.assign(window, {
    responderEnsayo(comando: string, args?: { repo?: string; canal?: Channel<SalidaTerminal>; accion?: string }) {
      if (comando === 'terminal_abrir') {
        if (estado === 'error') throw new Error('No se pudo abrir la carpeta del proyecto.');
        const repo = args?.repo ?? '/ejemplos/proyectos';
        const canal = args?.canal;
        const texto = '\x1b[1m' + repo.split('/').at(-1) + '\x1b[0m\r\n$ bun test\r\n\x1b[32m✓\x1b[0m 18 pruebas correctas\r\n\x1b[33mAviso:\x1b[0m una prueba omitida\r\n\x1b[34mDuración:\x1b[0m 0.28 s\r\n\r\n$ ';
        setTimeout(() => canal?.onmessage({ datos: btoa(unescape(encodeURIComponent(texto))), fin: estado === 'terminada' }), 150);
        return { id: 'terminal-ensayo-' + ++numero, titulo:'Terminal del proyecto', carpeta:repo, cli:null };
      }
      if (comando === 'objetivos') return args?.accion === 'listar_si_cambio' ? { version:'1', objetivos:[] } : [];
      if (comando === 'cuentas_agente_listar') return [];
      return null;
    },
  });
  if (estado === 'vacio') abrirTerminal();
  else {
    for (const proyecto of proyectos.lista.slice(0, estado === 'varias' ? 3 : 1)) abrirTerminal({ proyectoId:proyecto.id, repo:proyecto.repo });
    terminalesUI.activa = terminalesUI.solicitudes[0]?.clave;
  }
</script>

<div class="app-shell"><Principal /></div>
<style>.app-shell { display:flex; height:100dvh; overflow:hidden; }</style>
