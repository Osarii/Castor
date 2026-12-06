import { platform } from 'node:os';

export function entorno() {
  const comando = (...args: string[]) => {
    try {
      const resultado = Bun.spawnSync(args, { stdout: 'pipe', stderr: 'ignore' });
      return resultado.success ? resultado.stdout.toString().trim() || null : null;
    } catch {
      return null;
    }
  };
  return {
    plataforma: platform(),
    hostinfo: platform() === 'darwin' ? comando('/usr/bin/hostinfo')?.split('\n')
      .filter(linea => /processors are|Processor type|Primary memory/.test(linea)) ?? null : null,
    cpu: platform() === 'darwin' ? comando('sysctl', '-n', 'machdep.cpu.brand_string') : null,
    cpu_logicas: comando('sysctl', '-n', 'hw.logicalcpu'),
    ram_bytes: comando('sysctl', '-n', 'hw.memsize'),
    so: comando('sw_vers') ?? comando('uname', '-sr'),
    disco: comando('df', '-h', '.'),
    windows: platform() === 'win32' ? comando('powershell', '-NoProfile', '-Command',
      'Get-CimInstance Win32_Processor | Select Name,NumberOfLogicalProcessors; Get-CimInstance Win32_ComputerSystem | Select TotalPhysicalMemory; Get-CimInstance Win32_OperatingSystem | Select Caption,Version; Get-CimInstance Win32_LogicalDisk | Select DeviceID,Size,FreeSpace') : null,
    fiber_base: comando('git', 'rev-parse', 'HEAD'),
    git: comando('git', '--version'), rust: comando('cargo', '--version'), bun: Bun.version,
    cli: Object.fromEntries(['codex', 'claude', 'agy'].map(cli => [cli, comando(cli, '--version')])),
    modelo_auditor: process.env.BANCO_MODELO ?? null
  };
}

if (import.meta.main) console.log(JSON.stringify(entorno(), null, 2));
