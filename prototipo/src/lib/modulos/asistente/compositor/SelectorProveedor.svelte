<script lang="ts">
  import { onDestroy } from 'svelte';
  import { enEscritorio, informar } from '$lib/shell/escritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import type { Proveedor } from '../modelo';
  import type { OpcionCuenta } from '../cuentasConversar';
  import { etiquetaProveedor, etiquetaSelectorProveedor } from './compositorModelo';

  let {
    proveedores,
    proveedor,
    version = '',
    nombreCuenta = '',
    cargarCuentas,
    alElegirCuenta,
    comprobando = false,
    deshabilitado = false,
    alElegir,
    alComprobar,
  }: {
    proveedores: readonly Proveedor[];
    proveedor: Proveedor | '';
    version?: string;
    nombreCuenta?: string;
    cargarCuentas?: () => Promise<OpcionCuenta[]>;
    alElegirCuenta?: (id: string) => void;
    comprobando?: boolean;
    deshabilitado?: boolean;
    alElegir: (proveedor: Proveedor) => void;
    alComprobar: () => void;
  } = $props();

  let menuAnterior: { close: () => Promise<void> } | undefined;
  const etiqueta = $derived(etiquetaSelectorProveedor(proveedor, proveedores, version, comprobando, nombreCuenta));
  const bloqueado = $derived(deshabilitado || comprobando);

  onDestroy(() => {
    void menuAnterior?.close();
    menuAnterior = undefined;
  });

  async function abrirMenu(evento: MouseEvent) {
    if (bloqueado || !proveedores.length) return;
    const boton = evento.currentTarget as HTMLElement | null;
    const rect = boton?.getBoundingClientRect();
    try {
      const [{ Menu }, { LogicalPosition }] = await Promise.all([
        import('@tauri-apps/api/menu'),
        import('@tauri-apps/api/dpi'),
      ]);
      const cuentas = alElegirCuenta && cargarCuentas ? await cargarCuentas().catch(() => []) : [];
      await menuAnterior?.close();
      menuAnterior = undefined;
      const menu = await Menu.new({
        items: [...proveedores.map(item => ({
          id: `proveedor:${item}`,
          text: etiquetaProveedor(item, version),
          checked: item === proveedor,
          action: () => alElegir(item),
        })),
        ...(cuentas.length > 1 ? [
          { item: 'Separator' as const },
          ...cuentas.map(cuenta => ({
            id: `cuenta:${cuenta.id}`,
            text: `Cuenta «${cuenta.nombre}»`,
            checked: cuenta.enUso,
            action: () => alElegirCuenta?.(cuenta.id),
          })),
        ] : [])],
      });
      menuAnterior = menu;
      const posicion = rect ? new LogicalPosition(rect.left, rect.bottom) : undefined;
      await menu.popup(posicion);
    } catch (error) {
      informar(error);
    }
  }
</script>

{#if !proveedores.length}
  <button
    type="button"
    class="control-vista fantasma selector-proveedor sin-sesion"
    disabled={bloqueado}
    onclick={alComprobar}
  >
    <span class="texto-selector">{etiqueta}</span>
  </button>
{:else if enEscritorio}
  <button
    type="button"
    class="control-vista fantasma selector-proveedor"
    aria-label="Herramienta de IA"
    aria-haspopup="menu"
    disabled={bloqueado}
    onclick={abrirMenu}
  >
    <span class="texto-selector">{etiqueta}</span>
    <Icono nombre="abajo" tamano={13} />
  </button>
{:else}
  <select
    class="control-vista fantasma selector-select"
    aria-label="Herramienta de IA"
    value={proveedor}
    disabled={bloqueado}
    onchange={evento => {
      const elegido = evento.currentTarget.value as Proveedor;
      if (elegido) alElegir(elegido);
    }}
  >
    {#each proveedores as item (item)}
      <option value={item}>{etiquetaProveedor(item, version)}</option>
    {/each}
  </select>
{/if}

<style>
  .selector-proveedor,
  .selector-select {
    min-height: 24px;
    padding: 0 7px;
    font-size: var(--f-sec);
    color: var(--txt2);
    max-width: 100%;
  }

  .selector-proveedor {
    gap: 4px;
  }

  .selector-proveedor.sin-sesion {
    color: var(--txt3);
  }

  .texto-selector {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .selector-select {
    border-color: transparent;
    background-color: transparent;
    padding-inline-end: 24px;
  }
</style>
