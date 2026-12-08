import { limpiarErrorBiblioteca } from './catalogoServicio';
import { servicioInstalacion } from './instalacionServicio';
import { AVISO_PAPELERA, type OrigenCopia, type RevisionCopia } from './seguridadBibliotecaModelo';

export function estadoPapeleraBiblioteca() {
  let ocupada = $state(false);
  let mensaje = $state('');
  let error = $state('');
  let revisionesLocales = $state<RevisionCopia[]>([]);
  let revisionLocales = $state(0);

  async function desinstalar(
    origen: OrigenCopia, id: string, proyecto: string | null, repo: string | null,
    recargarInstalados: (proyecto: string) => Promise<void>,
  ) {
    if (ocupada || (origen === 'instalada' && !proyecto)) return;
    ocupada = true;
    mensaje = '';
    error = '';
    try {
      await servicioInstalacion().desinstalarCopia(origen, id, proyecto, repo);
      mensaje = AVISO_PAPELERA;
      if (origen === 'local') {
        revisionesLocales = revisionesLocales.filter(copia => copia.id !== id);
        revisionLocales += 1;
      } else if (proyecto) {
        await recargarInstalados(proyecto);
      }
    } catch (e) {
      error = limpiarErrorBiblioteca(e, 'No se pudo mover la copia a la Papelera.');
    } finally {
      ocupada = false;
    }
  }

  return {
    get ocupada() { return ocupada; },
    get mensaje() { return mensaje; },
    get error() { return error; },
    get revisionesLocales() { return revisionesLocales; },
    set revisionesLocales(copias: RevisionCopia[]) { revisionesLocales = copias; },
    get revisionLocales() { return revisionLocales; },
    reescanear() { revisionLocales += 1; },
    desinstalar,
  };
}
