<script lang="ts">
  import type { Proveedor } from '../modelo';
  import type { OpcionCuenta } from '../cuentasConversar';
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
    nombreCuenta = '',
    cargarCuentas,
    alElegirCuenta,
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
    nombreCuenta?: string;
    cargarCuentas?: () => Promise<OpcionCuenta[]>;
    alElegirCuenta?: (id: string) => void;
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
    {nombreCuenta}
    {cargarCuentas}
    {alElegirCuenta}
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
  footer {
    width: min(100%, 720px);
    align-self: center;
    padding: 8px 20px 18px;
    border: 0;
  }
  footer.portada {
    width: min(100%, 720px);
    padding: 10px 20px 20px;
  }
</style>
