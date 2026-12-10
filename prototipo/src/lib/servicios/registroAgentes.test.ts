import { expect, test } from 'bun:test';
import type { invoke } from '@tauri-apps/api/core';
import { crearServicioRegistro } from './registroAgentes';

test('el registro y las versiones comparten consultas y caducan por separado', async () => {
  const pedidos: string[] = [];
  let ahora = 0;
  const servicio = crearServicioRegistro((async (comando: string, args?: { id: string }) => {
    pedidos.push(args ? `${comando}:${args.id}` : comando);
    return args ? { ruta: `/bin/${args.id}`, version: '1.0.0' } : [];
  }) as typeof invoke, () => ahora);

  await Promise.all([servicio.consultarRegistro(), servicio.consultarRegistro(), servicio.consultarInstalacion('codex')]);
  ahora = 30_000;
  await servicio.consultarInstalacion('claude');
  await servicio.consultarRegistro();
  expect(pedidos).toEqual(['agentes_registro', 'agente_instalacion:codex', 'agente_instalacion:claude']);

  ahora = 60_000;
  await servicio.consultarRegistro();
  await servicio.consultarInstalacion('codex');
  await servicio.consultarInstalacion('claude');
  await servicio.consultarRegistro(true);
  expect(pedidos.slice(3)).toEqual(['agentes_registro', 'agente_instalacion:codex', 'agentes_registro']);
});
