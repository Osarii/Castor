-- Quimera · cambio 08 (aplicar en SQL Editor después de cambios-07).
-- Módulo «Escucha»: portal y gestión de reportes de errores, ideas y experiencias,
-- con seguimiento público mediante hash de clave privada, adjuntos seguros,
-- auditoría de acciones y preparación de misiones Fiber para consultores FDE.

-- 1. Tabla principal de reportes de Escucha
create table if not exists public.escucha_reportes (
  id uuid primary key default gen_random_uuid(),
  fde_id uuid references public.perfiles(id) on delete set null,
  kind text not null default 'bug'
    check (kind in ('bug', 'recomendacion', 'experiencia')),
  title text not null
    check (char_length(title) between 1 and 160),
  description text not null
    check (char_length(description) between 1 and 5000),
  steps text not null default ''
    check (char_length(steps) <= 5000),
  expected text not null default ''
    check (char_length(expected) <= 3000),
  version text not null default ''
    check (char_length(version) <= 80),
  platform text not null default ''
    check (char_length(platform) <= 80),
  name text not null default ''
    check (char_length(name) <= 80),
  email text not null default ''
    check (char_length(email) <= 120),
  consent boolean not null default false,
  status text not null default 'nuevo'
    check (status in ('nuevo', 'en_revision', 'planificado', 'resuelto', 'cerrado')),
  priority text not null default 'media'
    check (priority in ('baja', 'media', 'alta')),
  notes text not null default ''
    check (char_length(notes) <= 5000),
  tracking_hash text not null
    check (char_length(tracking_hash) = 64),
  history jsonb not null default '[]'::jsonb,
  mission jsonb,
  trabajo_id uuid references public.trabajos(id) on delete set null,
  creado timestamptz not null default now(),
  actualizado timestamptz not null default now()
);

-- Índices para búsqueda y relaciones
create index if not exists idx_escucha_reportes_fde on public.escucha_reportes (fde_id);
create index if not exists idx_escucha_reportes_status on public.escucha_reportes (status);
create index if not exists idx_escucha_reportes_kind on public.escucha_reportes (kind);
create index if not exists idx_escucha_reportes_priority on public.escucha_reportes (priority);
create index if not exists idx_escucha_reportes_creado on public.escucha_reportes (creado desc);
create index if not exists idx_escucha_reportes_tracking on public.escucha_reportes (tracking_hash);
create index if not exists idx_escucha_reportes_trabajo on public.escucha_reportes (trabajo_id);

-- Trigger de actualización temporal
create or replace function public.tocar_escucha_reporte() returns trigger
language plpgsql as $$
begin
  new.actualizado := now();
  return new;
end;
$$;

drop trigger if exists escucha_reporte_actualizado on public.escucha_reportes;
create trigger escucha_reporte_actualizado
  before update on public.escucha_reportes
  for each row execute function public.tocar_escucha_reporte();

-- 2. Adjuntos de reportes (validados previamente en Rust: máx 3 archivos, máx 3 MiB sumados)
create table if not exists public.escucha_adjuntos (
  id uuid primary key default gen_random_uuid(),
  reporte_id uuid not null references public.escucha_reportes(id) on delete cascade,
  nombre text not null check (char_length(nombre) between 1 and 160),
  mime text not null check (mime in ('image/png', 'image/jpeg', 'image/webp', 'text/plain')),
  datos text not null, -- Contenido base64 verificado
  tamano integer not null check (tamano > 0 and tamano <= 3145728),
  creado timestamptz not null default now()
);

create index if not exists idx_escucha_adjuntos_reporte on public.escucha_adjuntos (reporte_id);

-- 3. Auditoría de acciones de Escucha
create table if not exists public.escucha_auditoria (
  id uuid primary key default gen_random_uuid(),
  fde_id uuid references public.perfiles(id) on delete set null,
  reporte_id uuid references public.escucha_reportes(id) on delete cascade,
  accion text not null,
  detalle text not null default '',
  creado timestamptz not null default now()
);

create index if not exists idx_escucha_auditoria_fde on public.escucha_auditoria (fde_id, creado desc);
create index if not exists idx_escucha_auditoria_reporte on public.escucha_auditoria (reporte_id);

-- 4. Seguridad de nivel de fila (RLS estricta)
alter table public.escucha_reportes enable row level security;
alter table public.escucha_adjuntos enable row level security;
alter table public.escucha_auditoria enable row level security;

-- Cada FDE ve únicamente sus propios reportes asignados o creados
create policy escucha_reportes_fde_ve on public.escucha_reportes
  for select using (
    public.mi_rol() = 'fde' and fde_id = auth.uid()
  );

create policy escucha_reportes_fde_inserta on public.escucha_reportes
  for insert with check (
    public.mi_rol() = 'fde' and fde_id = auth.uid()
  );

create policy escucha_reportes_fde_actualiza on public.escucha_reportes
  for update using (
    public.mi_rol() = 'fde' and fde_id = auth.uid()
  ) with check (
    public.mi_rol() = 'fde' and fde_id = auth.uid()
  );

create policy escucha_reportes_fde_borra on public.escucha_reportes
  for delete using (
    public.mi_rol() = 'fde' and fde_id = auth.uid()
  );

-- Adjuntos: accesibles solo si el reporte pertenece al FDE autenticado
create policy escucha_adjuntos_fde_ve on public.escucha_adjuntos
  for select using (
    exists (
      select 1 from public.escucha_reportes r
      where r.id = reporte_id and r.fde_id = auth.uid()
    )
  );

create policy escucha_adjuntos_fde_inserta on public.escucha_adjuntos
  for insert with check (
    exists (
      select 1 from public.escucha_reportes r
      where r.id = reporte_id and r.fde_id = auth.uid()
    )
  );

create policy escucha_adjuntos_fde_borra on public.escucha_adjuntos
  for delete using (
    exists (
      select 1 from public.escucha_reportes r
      where r.id = reporte_id and r.fde_id = auth.uid()
    )
  );

-- Auditoría: solo el FDE consulta y registra sus acciones
create policy escucha_auditoria_fde_ve on public.escucha_auditoria
  for select using (
    public.mi_rol() = 'fde' and fde_id = auth.uid()
  );

create policy escucha_auditoria_fde_inserta on public.escucha_auditoria
  for insert with check (
    public.mi_rol() = 'fde' and fde_id = auth.uid()
  );

-- 5. Consulta de seguimiento público (con el id y la CLAVE privada; el hash se calcula aquí).
-- Así el hash guardado no sirve por sí solo para consultar: hace falta la clave original.
-- Nunca expone datos de contacto, notas privadas ni adjuntos internos.
create or replace function public.consultar_seguimiento_escucha(
  p_reporte_id uuid,
  p_clave text
)
returns table (
  id uuid,
  title text,
  kind text,
  status text,
  history jsonb,
  creado timestamptz,
  actualizado timestamptz
)
language plpgsql
security definer
set search_path = public
as $$
begin
  if p_clave is null or char_length(btrim(p_clave)) not between 1 and 128 then
    return;
  end if;
  return query
  select
    r.id,
    r.title,
    r.kind,
    r.status,
    r.history,
    r.creado,
    r.actualizado
  from public.escucha_reportes r
  where r.id = p_reporte_id
    and r.tracking_hash = encode(sha256(convert_to(btrim(p_clave), 'UTF8')), 'hex');
end;
$$;

-- Solo esta función es pública: quien consulta no necesita cuenta.
revoke all on function public.consultar_seguimiento_escucha(uuid, text) from public;
grant execute on function public.consultar_seguimiento_escucha(uuid, text) to anon, authenticated;
