<script lang="ts">
  import type { Proveedor } from '../modelo';
  import CajaPreguntaIA from './CajaPreguntaIA.svelte';
  import SugerenciasPortada from './SugerenciasPortada.svelte';
  import type { EstadoAvisoSesion, SugerenciaReal } from './compositorModelo';

  let {
    mensaje = $bindable(''),
    campo = $bindable<HTMLTextAreaElement | undefined>(undefined),
    visible = true,
    portada = false,
    ocupado = false,
    aplicando = false,
    comprobando = false,
    vozOcupada = false,
    proveedores,
    proveedor,
    version = '',
    avisoSesion = null,
    sugerencias,
    hayProyectos = false,
    alEnviar,
    alCancelar,
    alElegirProveedor,
    alComprobar,
    alEditando,
    alEscuchar,
    alOcuparVoz,
    alElegirSugerencia,
    alBuscar,
    alResumir,
    alPreparar,
  }: {
    mensaje?: string;
    campo?: HTMLTextAreaElement;
    visible?: boolean;
    portada?: boolean;
    ocupado?: boolean;
    aplicando?: boolean;
    comprobando?: boolean;
    vozOcupada?: boolean;
    proveedores: readonly Proveedor[];
    proveedor: Proveedor | '';
    version?: string;
    avisoSesion?: EstadoAvisoSesion | null;
    sugerencias: readonly SugerenciaReal[];
    hayProyectos?: boolean;
    alEnviar: (evento?: SubmitEvent) => void;
    alCancelar: () => void;
    alElegirProveedor: (proveedor: Proveedor) => void;
    alComprobar: () => void;
    alEditando: (activo: boolean) => void;
    alEscuchar: (activo: boolean) => void;
    alOcuparVoz: (activo: boolean) => void;
    alElegirSugerencia: (sugerencia: SugerenciaReal) => void;
    alBuscar: () => void;
    alResumir: () => void;
    alPreparar: () => void;
  } = $props();
</script>

<footer class:portada>
  <CajaPreguntaIA
    bind:mensaje
    bind:campo
    {visible}
    rows={portada ? 2 : 1}
    {ocupado}
    {aplicando}
    {comprobando}
    {vozOcupada}
    {proveedores}
    {proveedor}
    {version}
    {avisoSesion}
    {alEnviar}
    {alCancelar}
    {alElegirProveedor}
    {alComprobar}
    {alEditando}
    {alEscuchar}
    {alOcuparVoz}
  />
  {#if portada}
    <SugerenciasPortada
      {sugerencias}
      {hayProyectos}
      deshabilitarSugerencias={vozOcupada || !!mensaje.trim()}
      deshabilitarAcciones={vozOcupada}
      {alElegirSugerencia}
      {alBuscar}
      {alResumir}
      {alPreparar}
    />
  {/if}
</footer>

<style>
  footer { padding: 6px 12px 10px; border-top: 1px solid var(--linea); }
  footer.portada { width: min(100%, 41rem); align-self: center; border: 0; padding: 12px 22px; }
</style>
