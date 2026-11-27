-- Avisos de objetivos locales: sin trabajo_id, solo para el FDE autenticado.
-- Aplicar después de esquema.sql. No se ejecuta desde el cliente.
alter table public.avisos add column if not exists clave_origen text;
create unique index if not exists avisos_destinatario_clave_origen
  on public.avisos (destinatario_id, clave_origen);

drop policy if exists aviso_local_fde_crea on public.avisos;
create policy aviso_local_fde_crea on public.avisos for insert to authenticated
  with check (
    destinatario_id = auth.uid()
    and public.mi_rol() = 'fde'
    and trabajo_id is null
    and tipo = 'aprobacion'
    and clave_origen is not null
    and length(clave_origen) between 1 and 500
    and titulo = 'Quimera: necesita tu decisión'
    and detalle in (
      'Un objetivo espera tu decisión.',
      'Una fase espera tu aprobación.',
      'Una fase falló o quedó bloqueada. Revisa cómo continuar.',
      'Una fase está lista para revisión manual.',
      'Una fase verificada espera integración.'
    )
    and resuelto = false
  );
