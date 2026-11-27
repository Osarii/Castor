-- Quimera · cambio 10 (ISO/IEC 27001:2022 A.8.15, ISO/IEC 25010 Responsabilidad/No repudio, ISO/IEC 27701 Privacidad).
-- Aplicar en SQL Editor después de esquema.sql y cambios-08.sql.

-- ============================================================================
-- 1. BITÁCORA INMUTABLE DE AUDITORÍA Y NO REPUDIO (ISO 25010 + ISO 27001 A.8.15)
-- ============================================================================

create table if not exists public.auditoria_seguridad (
  id uuid primary key default gen_random_uuid(),
  actor_id uuid,
  actor_rol text not null default 'sistema',
  accion text not null,
  entidad text not null,
  entidad_id text not null,
  resumen text not null default '',
  metadatos jsonb not null default '{}'::jsonb,
  hash_evidencia text not null,
  creado timestamptz not null default now()
);

create index if not exists idx_auditoria_seguridad_creado
  on public.auditoria_seguridad (creado desc);
create index if not exists idx_auditoria_seguridad_actor
  on public.auditoria_seguridad (actor_id, creado desc);
create index if not exists idx_auditoria_seguridad_entidad
  on public.auditoria_seguridad (entidad, entidad_id);

alter table public.auditoria_seguridad enable row level security;

-- Lectura restringida: solo FDE o service_role. Sin políticas de INSERT/UPDATE/DELETE para clientes.
drop policy if exists auditoria_seguridad_fde_ve on public.auditoria_seguridad;
create policy auditoria_seguridad_fde_ve on public.auditoria_seguridad
  for select using (
    auth.role() = 'service_role' or public.mi_rol() = 'fde'
  );

-- Garantía técnica de inmutabilidad (no repudio): nadie puede modificar ni borrar registros.
create or replace function public.bloquear_modificacion_auditoria()
returns trigger
language plpgsql
security definer
set search_path = public, pg_temp
as $$
begin
  raise exception 'La tabla public.auditoria_seguridad es inmutable (ISO 25010 No repudio).';
end;
$$;

drop trigger if exists trg_auditoria_inmutable on public.auditoria_seguridad;
create trigger trg_auditoria_inmutable
  before update or delete on public.auditoria_seguridad
  for each row execute function public.bloquear_modificacion_auditoria();

-- Helper interno para insertar eventos firmados con hash SHA-256 de evidencia.
create or replace function public.registrar_auditoria_seguridad(
  p_actor_id uuid,
  p_actor_rol text,
  p_accion text,
  p_entidad text,
  p_entidad_id text,
  p_resumen text,
  p_metadatos jsonb default '{}'::jsonb
)
returns void
language plpgsql
security definer
set search_path = public, pg_temp
as $$
declare
  v_ahora timestamptz := now();
  v_carga text;
  v_hash text;
begin
  v_carga := concat_ws(
    '|',
    coalesce(p_actor_id::text, 'sistema'),
    coalesce(p_actor_rol, 'sistema'),
    p_accion,
    p_entidad,
    p_entidad_id,
    coalesce(p_metadatos::text, '{}'),
    to_char(v_ahora at time zone 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"')
  );
  v_hash := encode(sha256(convert_to(v_carga, 'UTF8')), 'hex');

  insert into public.auditoria_seguridad (
    actor_id,
    actor_rol,
    accion,
    entidad,
    entidad_id,
    resumen,
    metadatos,
    hash_evidencia,
    creado
  ) values (
    p_actor_id,
    coalesce(p_actor_rol, 'sistema'),
    p_accion,
    p_entidad,
    p_entidad_id,
    coalesce(p_resumen, ''),
    coalesce(p_metadatos, '{}'::jsonb),
    v_hash,
    v_ahora
  );
end;
$$;

revoke all on function public.registrar_auditoria_seguridad(uuid, text, text, text, text, text, jsonb) from public;
grant execute on function public.registrar_auditoria_seguridad(uuid, text, text, text, text, text, jsonb) to service_role;

-- ============================================================================
-- 2. TRIGGERS DE TRAZABILIDAD Y NO REPUDIO EN ENTIDADES CRÍTICAS
-- ============================================================================

-- 2.1 Trabajos: creación, asignación de FDE, cambios de estado y aceptación de propuesta.
create or replace function public.auditar_trabajos()
returns trigger
language plpgsql
security definer
set search_path = public, pg_temp
as $$
declare
  v_actor uuid := auth.uid();
  v_rol text := coalesce(public.mi_rol(), 'service_role');
  v_accion text;
  v_resumen text;
begin
  if tg_op = 'INSERT' then
    perform public.registrar_auditoria_seguridad(
      coalesce(v_actor, new.empresario_id),
      v_rol,
      'trabajo.creado',
      'trabajos',
      new.id::text,
      'Trabajo creado en estado ' || new.estado,
      jsonb_build_object(
        'empresario_id', new.empresario_id,
        'fde_id', new.fde_id,
        'estado', new.estado
      )
    );
    return new;
  end if;

  if tg_op = 'UPDATE' then
    if new.estado is distinct from old.estado or new.fde_id is distinct from old.fde_id then
      if old.estado = 'propuesta' and new.estado = 'aceptado' then
        v_accion := 'trabajo.propuesta_aceptada';
        v_resumen := 'El empresario aceptó formalmente la propuesta (no repudio).';
      elsif old.fde_id is null and new.fde_id is not null then
        v_accion := 'trabajo.asignado_fde';
        v_resumen := 'Trabajo tomado por FDE (' || old.estado || ' -> ' || new.estado || ').';
      else
        v_accion := 'trabajo.estado_cambiado';
        v_resumen := 'Cambio de estado: ' || old.estado || ' -> ' || new.estado;
      end if;

      perform public.registrar_auditoria_seguridad(
        v_actor,
        v_rol,
        v_accion,
        'trabajos',
        new.id::text,
        v_resumen,
        jsonb_build_object(
          'estado_anterior', old.estado,
          'estado_nuevo', new.estado,
          'fde_anterior', old.fde_id,
          'fde_nuevo', new.fde_id
        )
      );
    end if;
    return new;
  end if;

  return new;
end;
$$;

drop trigger if exists trg_auditar_trabajos on public.trabajos;
create trigger trg_auditar_trabajos
  after insert or update on public.trabajos
  for each row execute function public.auditar_trabajos();

-- 2.2 Códigos QR de vinculación: emisión y canje.
create or replace function public.auditar_codigos_vinculacion()
returns trigger
language plpgsql
security definer
set search_path = public, pg_temp
as $$
declare
  v_actor uuid := coalesce(auth.uid(), new.usuario_id);
  v_rol text := coalesce(public.mi_rol(), 'service_role');
begin
  if tg_op = 'INSERT' then
    perform public.registrar_auditoria_seguridad(
      v_actor,
      v_rol,
      'qr.emitido',
      'codigos_vinculacion',
      encode(sha256(convert_to(new.codigo, 'UTF8')), 'hex'),
      'Código QR de un solo uso generado.',
      jsonb_build_object('usuario_id', new.usuario_id, 'expira', new.expira)
    );
  elsif tg_op = 'UPDATE' and old.usado = false and new.usado = true then
    perform public.registrar_auditoria_seguridad(
      v_actor,
      v_rol,
      'qr.canjeado',
      'codigos_vinculacion',
      encode(sha256(convert_to(new.codigo, 'UTF8')), 'hex'),
      'Código QR canjeado para iniciar sesión móvil.',
      jsonb_build_object('usuario_id', new.usuario_id)
    );
  end if;
  return new;
end;
$$;

drop trigger if exists trg_auditar_codigos_vinculacion on public.codigos_vinculacion;
create trigger trg_auditar_codigos_vinculacion
  after insert or update on public.codigos_vinculacion
  for each row execute function public.auditar_codigos_vinculacion();

-- 2.3 Dispositivos: vinculación y revocación.
create or replace function public.auditar_dispositivos()
returns trigger
language plpgsql
security definer
set search_path = public, pg_temp
as $$
declare
  v_actor uuid := auth.uid();
  v_rol text := coalesce(public.mi_rol(), 'service_role');
begin
  if tg_op = 'INSERT' then
    perform public.registrar_auditoria_seguridad(
      coalesce(v_actor, new.usuario_id),
      v_rol,
      'dispositivo.vinculado',
      'dispositivos',
      new.id::text,
      'Dispositivo vinculado: ' || new.nombre,
      jsonb_build_object('usuario_id', new.usuario_id, 'nombre', new.nombre)
    );
    return new;
  elsif tg_op = 'DELETE' then
    perform public.registrar_auditoria_seguridad(
      coalesce(v_actor, old.usuario_id),
      v_rol,
      'dispositivo.desvinculado',
      'dispositivos',
      old.id::text,
      'Dispositivo revocado/desvinculado: ' || old.nombre,
      jsonb_build_object('usuario_id', old.usuario_id, 'nombre', old.nombre)
    );
    return old;
  end if;
  return null;
end;
$$;

drop trigger if exists trg_auditar_dispositivos on public.dispositivos;
create trigger trg_auditar_dispositivos
  after insert or delete on public.dispositivos
  for each row execute function public.auditar_dispositivos();

-- ============================================================================
-- 3. PRIVACIDAD, RETENCIÓN Y DERECHO DE SUPRESIÓN (ISO/IEC 27701)
-- ============================================================================

-- 3.1 Trazabilidad del consentimiento en reportes públicos (si existe escucha_reportes).
do $$
begin
  if to_regclass('public.escucha_reportes') is not null then
    alter table public.escucha_reportes
      add column if not exists consent_version text not null default 'v1';
    alter table public.escucha_reportes
      add column if not exists consent_at timestamptz;
  end if;
end $$;

-- 3.2 Purga programable de datos expirados (ejecutar periódicamente con pg_cron o service_role).
create or replace function public.purgar_datos_expirados_iso(
  p_dias_codigos integer default 1,
  p_dias_reportes integer default 180
)
returns jsonb
language plpgsql
security definer
set search_path = public, pg_temp
as $$
declare
  v_codigos_borrados integer := 0;
  v_reportes_anonimizados integer := 0;
begin
  if p_dias_codigos < 0 or p_dias_reportes < 1 then
    raise exception 'Parámetros de retención inválidos.';
  end if;

  delete from public.codigos_vinculacion
  where usado = true
     or expira < now() - make_interval(days => p_dias_codigos);
  get diagnostics v_codigos_borrados = row_count;

  if to_regclass('public.escucha_reportes') is not null then
    update public.escucha_reportes
    set name = '',
        email = ''
    where creado < now() - make_interval(days => p_dias_reportes)
      and (name <> '' or email <> '');
    get diagnostics v_reportes_anonimizados = row_count;
  end if;

  perform public.registrar_auditoria_seguridad(
    null,
    'service_role',
    'privacidad.purga_retencion',
    'sistema',
    'retencion',
    'Ejecución de purga y anonimización por política de retención ISO 27701.',
    jsonb_build_object(
      'codigos_borrados', v_codigos_borrados,
      'reportes_anonimizados', v_reportes_anonimizados
    )
  );

  return jsonb_build_object(
    'codigos_borrados', v_codigos_borrados,
    'reportes_anonimizados', v_reportes_anonimizados
  );
end;
$$;

revoke all on function public.purgar_datos_expirados_iso(integer, integer) from public;
grant execute on function public.purgar_datos_expirados_iso(integer, integer) to service_role;

-- 3.3 Derecho de supresión / anonimización (ARCO / ISO 27701) para el usuario autenticado.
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
begin
  if v_uid is null then
    raise exception 'Se requiere sesión autenticada.';
  end if;

  delete from public.dispositivos where usuario_id = v_uid;
  get diagnostics v_dispositivos = row_count;

  delete from public.codigos_vinculacion where usuario_id = v_uid;
  get diagnostics v_codigos = row_count;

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
      'codigos_eliminados', v_codigos
    )
  );

  return jsonb_build_object(
    'ok', true,
    'dispositivos_eliminados', v_dispositivos,
    'codigos_eliminados', v_codigos
  );
end;
$$;

revoke all on function public.eliminar_mis_datos_privacidad() from public;
grant execute on function public.eliminar_mis_datos_privacidad() to authenticated;
