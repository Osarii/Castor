import { invoke } from '@tauri-apps/api/core';

export type Destino = 'pruebas' | 'implementador';
export interface Permiso { nombre: string; objetivo: string; tarea: string; destino: Destino }
export interface ListaSecretos { nombres: string[]; permisos: Permiso[] }

export function nombrePermitido(nombre: string): boolean {
  return /^[A-Z][A-Z0-9_]{1,63}$/.test(nombre)
    && !['PATH', 'HOME', 'TMPDIR', 'TMP', 'TEMP', 'USER', 'LOGNAME', 'SHELL', 'LANG', 'TERM', 'IFS', 'ENV', 'BASH_ENV', 'ZDOTDIR', 'PWD', 'NODE_OPTIONS', 'PYTHONPATH', 'PYTHONSTARTUP', 'PERL5OPT', 'RUBYOPT', 'JAVA_TOOL_OPTIONS', 'RUSTFLAGS', 'RUSTC', 'RUSTC_WRAPPER', 'SSH_AUTH_SOCK', 'NODE_PATH', 'NODE_EXTRA_CA_CERTS', 'PYTHONHOME', 'PERL5LIB', 'RUBYLIB', 'GEM_HOME', 'CLASSPATH', 'GOFLAGS', 'MAKEFLAGS', 'PROMPT_COMMAND', 'SHELLOPTS', 'BASHOPTS', 'PS4', 'CDPATH', 'GLOBIGNORE', 'SSL_CERT_FILE', 'SSL_CERT_DIR', 'NO_COLOR'].includes(nombre)
    && !['LD_', 'DYLD_', 'GIT_', 'CARGO_', 'CODEX_', 'CLAUDE_', 'ORCHESTOR_', 'CASTOR_', 'XDG_', 'LC_', 'NPM_CONFIG_', 'BUN_', 'RUSTUP_', 'BASH_FUNC_'].some((p) => nombre.startsWith(p))
    && !nombre.endsWith('_PROXY') && !nombre.endsWith('_BASE_URL');
}

export function valorPermitido(valor: string): boolean {
  const bytes = new TextEncoder().encode(valor).length;
  return bytes >= 8 && bytes <= 4096 && !/[\0\n\r]/.test(valor);
}

export const listarSecretos = () => invoke<ListaSecretos>('secretos', { accion: 'listar', datos: {} });
export const guardarSecreto = (nombre: string, valor: string) => invoke('secretos', { accion: 'guardar', datos: { nombre, valor } });
export const borrarSecreto = (nombre: string) => invoke('secretos', { accion: 'borrar', datos: { nombre } });
export const aprobarSecreto = (permiso: Permiso) => invoke('secretos', { accion: 'aprobar', datos: { ...permiso, confirmado: true } });
export const revocarSecreto = (permiso: Permiso) => invoke('secretos', { accion: 'revocar', datos: permiso });
