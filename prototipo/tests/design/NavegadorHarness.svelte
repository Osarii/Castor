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
  import { usarNavegacion } from '../../src/lib/estado/navegacion.svelte';
  import { buscarEnNavegador } from '../../src/lib/shell/estadoInternet.svelte';
  import { servidoresVista } from '../../src/lib/modulos/design/servidoresVista.svelte';
  import Principal from '../../src/lib/shell/Principal.svelte';
  import type { Proyecto } from '../../src/lib/tipos';
  import type { AreaWeb } from '../../src/lib/modulos/internet/geometria';
  import type { PaginaInternet } from '../../src/lib/modulos/internet/servicio';

  const estado = new URLSearchParams(location.search).get('estado') ?? 'inicio';
  iniciarAccesibilidad();
  authFde.usuario = { id:'ensayo', correo:'prueba@quimera.local', nombre:'Osarii', github:'osarii', nombreGithub:'Osarii', esFde:true } as typeof authFde.usuario;
  proyectos.lista = (estado === 'vacio' ? [] : ['Vigilia de libros', 'Agenda de partidos', 'Mapa de senderos']).map((nombre, i): Proyecto => ({
    id:String(i), nombre, iniciales:nombre[0], color:'var(--txt)', estado:'ok', estadoTexto:'', subtitulo:'',
    x:0, y:0, resumen:{ texto:'', pasos:0, filas:[] }, etapas:[], tareas:[], dispositivo:'', repo:'/ejemplos/proyectos/' + nombre.toLowerCase().replaceAll(' ', '-'),
  }));
  proyectos.cargado = true;
  tareasUI.cargado = true;
  for (const proyecto of proyectos.lista) servidoresVista[proyecto.id] = 'http://localhost:' + (5173 + Number(proyecto.id));
  const canvas = document.createElement('canvas');
  canvas.width = 320; canvas.height = 180;
  const ctx = canvas.getContext('2d')!;
  ctx.fillStyle = '#ece8e1'; ctx.fillRect(0, 0, 320, 180);
  ctx.fillStyle = '#24303e'; ctx.fillRect(0, 0, 70, 180);
  ctx.font = 'bold 18px sans-serif'; ctx.fillText('Vigilia de libros', 88, 38);
  ctx.fillStyle = '#b6b3ad'; for (let i = 0; i < 3; i++) ctx.fillRect(88, 60 + i * 33, 206, 22);
  const screenshot = canvas.toDataURL().split(',')[1];
  let pagina: PaginaInternet = { url:null, tabs:[] };
  let marco = $state<AreaWeb | null>(null);
  let titulo = $state('Vigilia de libros');
  Object.assign(window, {
    responderEnsayo(comando: string, args?: { accion?: string; action?: string; data?: Record<string, unknown> }) {
      if (comando === 'internet_browser') {
        if (args?.action === 'reset') return 1;
        if (args?.action === 'layout') {
          const d = args.data;
          marco = d?.visible && pagina.url ? { x:Number(d.x), y:Number(d.y), width:Number(d.width), height:Number(d.height) } : null;
        }
        if (args?.action === 'close') marco = null;
        if (args?.action === 'tab_new' && pagina.url) {
          pagina.tabs = [...pagina.tabs.map(t => ({ ...t, active:false })), { id:crypto.randomUUID(), title:titulo, url:pagina.url, active:true }];
        }
        if (args?.action === 'tab_switch') {
          pagina.tabs = pagina.tabs.map(t => ({ ...t, active:t.id === args.data?.id }));
          pagina.url = pagina.tabs.find(t => t.active)?.url ?? null;
        }
        if (args?.action === 'tab_close') {
          pagina.tabs = pagina.tabs.filter(t => t.id !== args.data?.id);
          if (!pagina.tabs.some(t => t.active) && pagina.tabs.length) pagina.tabs[0].active = true;
          pagina.url = pagina.tabs.find(t => t.active)?.url ?? null;
          if (!pagina.url) marco = null;
        }
        if (args?.action === 'navigate') {
          if (estado === 'error') throw new Error('La página no respondió. Revisá la dirección.');
          const url = String(args.data?.url);
          pagina = { url, tabs:[{ id:'a', title:'Vigilia de libros', url, active:true }, { id:'b', title:'Documentación', url:'https://example.org/', active:false }] };
        }
        titulo = pagina.tabs.find(t => t.active)?.title ?? "Vigilia de libros";
        return structuredClone(pagina);
      }
      if (comando === 'design_mode') {
        const id = String(args?.data?.project_id);
        if (args?.action === 'captures') return id === '0' ? [{ id:'captura-1', project_id:id, original:{ screenshot, url:servidoresVista[id] }, drawings:[], comment:'' }] : [];
        if (args?.action === 'server_status') return { running:id !== '2' };
        if (args?.action === 'preview_probe') return id === '0';
      }
      if (comando === 'objetivos') return args?.accion === 'listar_si_cambio' ? { version:'1', objetivos:[] } : [];
      return null;
    },
  });
  usarNavegacion().irSeccion('navegador');
  if (estado === 'abierta' || estado === 'error') buscarEnNavegador('http://localhost:5173');
</script>

<div class="app-shell"><Principal /></div>
{#if marco}
  <div class="vista-ensayo" aria-label="Vista web de ejemplo" style:left={marco.x + 'px'} style:top={marco.y + 'px'} style:width={marco.width + 'px'} style:height={marco.height + 'px'}>
    <div class="menu-ensayo"><strong>Vigilia</strong><span>Biblioteca</span><span>En lectura</span><span>Terminados</span></div>
    <div class="libros"><h2>{titulo}</h2><p>Tu lista de lectura</p>
      {#each ['La sombra del viento', 'El infinito en un junco', 'El año del pensamiento mágico'] as libro}<div class="libro">{libro}</div>{/each}
    </div>
  </div>
{/if}
<style>
  .app-shell { display:flex; height:100dvh; overflow:hidden; }
  .vista-ensayo { position:fixed; z-index:20; pointer-events:none; display:grid; grid-template-columns:180px minmax(0,1fr); overflow:hidden; background:var(--hoy-suave); color:var(--txt); font:16px var(--sans); }
  .menu-ensayo { display:flex; flex-direction:column; gap:22px; padding:30px 22px; background:var(--hoy-fila); }
  .menu-ensayo strong { font-size:24px; }
  .libros { padding:40px; }
  .libros h2 { font-size:38px; margin:0; }
  .libro { padding:18px 0; border-bottom:1px solid var(--linea); }
</style>
