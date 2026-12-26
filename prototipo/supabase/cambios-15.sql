-- Quimera · cambio 15: equipos_movil para acceso desde iPhone con GitHub (sin aprobación en la Mac).
-- Aplicar en SQL Editor después de cambios-14.sql. No aplicar automáticamente; lo revisa y ejecuta Jared.

create table if not exists public.equipos_movil (
  usuario_id uuid not null references auth.users (id) on delete cascade,
  equipo_id text not null check (char_length(equipo_id) between 8 and 100),
  nombre text not null check (char_length(btrim(nombre)) between 1 and 80),
  direccion text not null check (
    direccion ~ '^100\.(6[4-9]|[7-9][0-9]|1[01][0-9]|12[0-7])\.(25[0-5]|2[0-4][0-9]|1[0-9]{2}|[1-9]?[0-9])\.(25[0-5]|2[0-4][0-9]|1[0-9]{2}|[1-9]?[0-9]):8790$'
  ),
  actualizado timestamptz not null default now(),
  primary key (usuario_id, equipo_id)
);

alter table public.equipos_movil enable row level security;

revoke all on table public.equipos_movil from public;
revoke all on table public.equipos_movil from anon;
grant select, insert, update, delete on table public.equipos_movil to authenticated;
grant all on table public.equipos_movil to service_role;

drop policy if exists equipos_movil_dueno_ver on public.equipos_movil;
create policy equipos_movil_dueno_ver on public.equipos_movil
  for select to authenticated
  using (auth.uid() = usuario_id);

drop policy if exists equipos_movil_dueno_insertar on public.equipos_movil;
create policy equipos_movil_dueno_insertar on public.equipos_movil
  for insert to authenticated
  with check (auth.uid() = usuario_id);

drop policy if exists equipos_movil_dueno_actualizar on public.equipos_movil;
create policy equipos_movil_dueno_actualizar on public.equipos_movil
  for update to authenticated
  using (auth.uid() = usuario_id)
  with check (auth.uid() = usuario_id);

drop policy if exists equipos_movil_dueno_borrar on public.equipos_movil;
create policy equipos_movil_dueno_borrar on public.equipos_movil
  for delete to authenticated
  using (auth.uid() = usuario_id);

-- Máximo 10 equipos por cuenta.
create or replace function public.limitar_equipos_movil()
returns trigger
language plpgsql
security definer
set search_path = public, pg_temp
as $$
declare
  v_total integer;
begin
  -- Serializar altas simultáneas del mismo usuario para que el tope de 10 no falle por carrera.
  perform pg_advisory_xact_lock(hashtextextended(new.usuario_id::text, 15));

  -- En upsert sobre una fila existente no se aumenta el conteo.
  if exists (
    select 1 from public.equipos_movil
    where usuario_id = new.usuario_id and equipo_id = new.equipo_id
  ) then
    return new;
  end if;

  select count(*) into v_total
  from public.equipos_movil
  where usuario_id = new.usuario_id;

  if v_total >= 10 then
    raise exception 'Ya tenés 10 Macs registradas en tu cuenta.';
  end if;
  return new;
end;
$$;

drop trigger if exists trg_limitar_equipos_movil on public.equipos_movil;
create trigger trg_limitar_equipos_movil
  before insert on public.equipos_movil
  for each row execute function public.limitar_equipos_movil();

-- Derecho de supresión / anonimización (ISO 27701): incluye equipos_movil.
create or replace function public.eliminar_mis_datos_privacidad()
returns jsonb
language plpgsql
security definer
set search_path = public, pg_temp
as $$
declare
  v_uid uuid := auth.uid();
  v_rol text := coalesce(public.mi_rol(), 'empresario');
  v_dispositivos integer := 0;
  v_codigos integer := 0;
  v_equipos integer := 0;
begin
  if v_uid is null then
    raise exception 'Se requiere sesión autenticada.';
  end if;

  delete from public.dispositivos where usuario_id = v_uid;
  get diagnostics v_dispositivos = row_count;

  delete from public.codigos_vinculacion where usuario_id = v_uid;
  get diagnostics v_codigos = row_count;

  delete from public.equipos_movil where usuario_id = v_uid;
  get diagnostics v_equipos = row_count;

  update public.perfiles
  set nombre = 'Usuario eliminado',
      negocio = ''
  where id = v_uid;

  perform public.registrar_auditoria_seguridad(
    v_uid,
    v_rol,
    'privacidad.supresion_solicitada',
    'perfiles',
    v_uid::text,
    'El usuario ejerció su derecho de supresión/anonimización (ISO 27701).',
    jsonb_build_object(
      'dispositivos_eliminados', v_dispositivos,
      'codigos_eliminados', v_codigos,
      'equipos_movil_eliminados', v_equipos
    )
  );

  return jsonb_build_object(
    'ok', true,
    'dispositivos_eliminados', v_dispositivos,
    'codigos_eliminados', v_codigos,
    'equipos_movil_eliminados', v_equipos
  );
end;
$$;

revoke all on function public.eliminar_mis_datos_privacidad() from public;
grant execute on function public.eliminar_mis_datos_privacidad() to authenticated;
