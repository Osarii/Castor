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
  import { usarNavegacion } from '../../src/lib/estado/navegacion.svelte';
  import { proyectos, tareasUI } from '../../src/lib/estado';
  import Principal from '../../src/lib/shell/Principal.svelte';

  const estado = new URLSearchParams(location.search).get('estado') ?? 'conectados';
  const conCuentas = estado !== 'nada';
  const conexiones = new Set(conCuentas ? ['gmail', 'spotify', 'linear', 'netlify'] : []);
  const tarjetas = [{ id: 'mapa', idList: 'pendientes', name: 'Imprimir el mapa', desc: 'Llevá una copia para el grupo.' }];
  const ingenieria = ['gitlab', 'linear', 'supabase', 'netlify', 'sentry', 'vercel', 'cloudflare', 'render', 'terraform'];

  iniciarAccesibilidad();
  authFde.usuario = { id: 'ensayo', correo: 'prueba@quimera.local', nombre: 'Osarii', github: 'osarii', nombreGithub: 'Osarii', esFde: true } as typeof authFde.usuario;
  proyectos.cargado = true;
  tareasUI.cargado = true;

  Object.assign(window, {
    responderEnsayoComplementos(comando: string, argumentos?: {
      proveedor?: string; servicio?: string; lista?: string; tarjeta?: string; titulo?: string; descripcion?: string;
    }) {
      switch (comando) {
        case 'integraciones_estado':
          if (estado === 'error') throw Error('No se pudo consultar Gmail, Trello y Spotify.');
          return ['gmail', 'spotify', 'trello'].map(proveedor => ({ proveedor, conectado: conexiones.has(proveedor) }));
        case 'devtools_estado':
          return { github: { disponible: conCuentas, conectado: conCuentas }, postman: { disponible: estado !== 'error' && conCuentas } };
        case 'devtools_servicios_estado':
          return ingenieria.map(servicio => ({ servicio, conectado: conexiones.has(servicio) }));
        case 'integraciones_desconectar':
          conexiones.delete(argumentos?.proveedor ?? ''); return null;
        case 'devtools_servicios_conectar':
          conexiones.add(argumentos?.servicio ?? ''); return { elementos: [{ nombre: 'Proyecto del sendero', tipo: 'Proyecto' }] };
        case 'devtools_servicios_desconectar':
          conexiones.delete(argumentos?.servicio ?? ''); return null;
        case 'devtools_servicios_listar':
          return { elementos: [{ nombre: 'Proyecto del sendero', tipo: 'Proyecto', detalle: 'Actualizado hoy' }] };
        case 'trello_conectar':
          conexiones.add('trello'); return null;
        case 'trello_tableros':
          return [{ id: 'paseo', name: 'Paseo al mirador' }];
        case 'trello_listas':
          return [{ id: 'pendientes', name: 'Pendientes' }, { id: 'listas', name: 'Listas' }];
        case 'trello_tarjetas':
          return tarjetas.filter(tarjeta => tarjeta.idList === argumentos?.lista);
        case 'trello_crear_tarjeta':
          tarjetas.push({
            id: crypto.randomUUID(), idList: argumentos?.lista ?? 'pendientes',
            name: argumentos?.titulo ?? '', desc: argumentos?.descripcion ?? '',
          });
          return null;
        case 'trello_editar_tarjeta': {
          const tarjeta = tarjetas.find(tarjeta => tarjeta.id === argumentos?.tarjeta);
          if (tarjeta) {
            tarjeta.name = argumentos?.titulo ?? '';
            tarjeta.desc = argumentos?.descripcion ?? '';
          }
          return null;
        }
        case 'trello_mover_tarjeta': {
          const tarjeta = tarjetas.find(tarjeta => tarjeta.id === argumentos?.tarjeta);
          if (tarjeta && argumentos?.lista) tarjeta.idList = argumentos.lista;
          return null;
        }
        case 'gmail_listar':
          return [{
            id: 'basica', snippet: 'El domingo podemos salir a las ocho y llevar el mapa impreso.',
            headers: [{ name: 'Subject', value: 'Salida al mirador' }, { name: 'From', value: 'Ana' }],
          }];
        case 'gmail_leer':
          return { id: 'basica', asunto: 'Salida al mirador', de: 'Ana', fecha: '22 dic 2026', texto: 'El domingo podemos salir a las ocho y llevar el mapa impreso.' };
        case 'spotify_actual':
          return { is_playing: true, item: { name: 'A la orilla', artists: [{ name: 'Banda del Valle' }] } };
        case 'spotify_buscar':
          return { tracks: { items: [{ id: 'orilla', name: 'A la orilla', artists: [{ name: 'Banda del Valle' }] }] } };
        case 'devtools_github_repos':
          return [{ nameWithOwner: 'quimera-ejemplo/mapa-del-sendero', isPrivate: true }];
        default:
          return null;
      }
    },
  });
  usarNavegacion().irSeccion('complementos');

  function abrirPanel(nodo: HTMLElement) {
    if (estado !== 'abierto') return;
    const observador = new MutationObserver(() => {
      const fila = nodo.querySelector<HTMLButtonElement>('[data-complemento="gmail"] button[aria-label*="Conectado"]');
      if (!fila) return;
      observador.disconnect();
      fila.click();
    });
    observador.observe(nodo, { attributes: true, childList: true, subtree: true });
    return { destroy: () => observador.disconnect() };
  }
</script>

<div class="app-shell" use:abrirPanel><Principal /></div>

<style>
  .app-shell { display:flex; height:100dvh; overflow:hidden; }
</style>
