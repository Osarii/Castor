-- Quimera · esquema inicial de Supabase (aplicar en SQL Editor, una sola vez).
-- Roles: 'empresario' (por defecto al registrarse) y 'fde' (solo lo asigna un administrador).

create table public.perfiles (
  id uuid primary key references auth.users(id) on delete cascade,
  rol text not null default 'empresario' check (rol in ('empresario', 'fde')),
  nombre text not null default '',
  negocio text not null default '',
  creado timestamptz not null default now()
);

create table public.trabajos (
  id uuid primary key default gen_random_uuid(),
  empresario_id uuid not null references public.perfiles(id) on delete cascade,
  fde_id uuid references public.perfiles(id) on delete set null,
  titulo text not null,
  resumen text not null default '',
  estado text not null default 'recibido'
    check (estado in ('recibido', 'revision', 'propuesta', 'aceptado', 'en_marcha', 'terminado')),
  reparaciones int not null default 0,
  creado timestamptz not null default now(),
  actualizado timestamptz not null default now()
);

create table public.eventos_trabajo (
  id uuid primary key default gen_random_uuid(),
  trabajo_id uuid not null references public.trabajos(id) on delete cascade,
  tipo text not null,
  texto text not null default '',
  creado timestamptz not null default now()
);

create table public.avisos (
  id uuid primary key default gen_random_uuid(),
  destinatario_id uuid not null references public.perfiles(id) on delete cascade,
  trabajo_id uuid references public.trabajos(id) on delete cascade,
  tipo text not null,
  titulo text not null,
  detalle text not null default '',
  resuelto boolean not null default false,
  creado timestamptz not null default now()
);

create table public.dispositivos (
  id uuid primary key default gen_random_uuid(),
  usuario_id uuid not null references public.perfiles(id) on delete cascade,
  nombre text not null,
  vinculado timestamptz not null default now()
);

-- Códigos de un solo uso para el QR; el canje lo hace una Edge Function con la clave de servicio.
create table public.codigos_vinculacion (
  codigo text primary key,
  usuario_id uuid not null references public.perfiles(id) on delete cascade,
  expira timestamptz not null,
  usado boolean not null default false
);

-- Perfil automático al registrarse; el rol siempre empieza como empresario.
create function public.crear_perfil() returns trigger
language plpgsql security definer set search_path = public as $$
begin
  insert into public.perfiles (id, nombre, negocio)
  values (new.id,
          coalesce(new.raw_user_meta_data->>'nombre', ''),
          coalesce(new.raw_user_meta_data->>'negocio', ''));
  return new;
end $$;
create trigger al_registrar after insert on auth.users
  for each row execute function public.crear_perfil();

create function public.mi_rol() returns text
language sql stable security definer set search_path = public as
$$ select rol from public.perfiles where id = auth.uid() $$;

alter table public.perfiles enable row level security;
alter table public.trabajos enable row level security;
alter table public.eventos_trabajo enable row level security;
alter table public.avisos enable row level security;
alter table public.dispositivos enable row level security;
alter table public.codigos_vinculacion enable row level security;

-- Perfiles: cada quien ve el suyo; el FDE ve los de los empresarios con trabajo asignado o abierto.
create policy perfil_propio on public.perfiles for select using (id = auth.uid());
create policy perfil_actualizar on public.perfiles for update
  using (id = auth.uid()) with check (id = auth.uid() and rol = public.mi_rol());
create policy perfil_fde_ve_clientes on public.perfiles for select using (
  public.mi_rol() = 'fde' and exists (
    select 1 from public.trabajos t
    where t.empresario_id = perfiles.id and (t.fde_id = auth.uid() or t.fde_id is null)));

-- Trabajos.
create policy trabajo_empresario on public.trabajos for all
  using (empresario_id = auth.uid()) with check (empresario_id = auth.uid());
create policy trabajo_fde_ve on public.trabajos for select using (
  public.mi_rol() = 'fde' and (fde_id = auth.uid() or fde_id is null));
create policy trabajo_fde_actualiza on public.trabajos for update using (
  public.mi_rol() = 'fde' and (fde_id = auth.uid() or fde_id is null))
  with check (public.mi_rol() = 'fde' and fde_id = auth.uid());

-- Eventos: quien puede ver el trabajo ve su línea de tiempo.
create policy evento_ver on public.eventos_trabajo for select using (
  exists (select 1 from public.trabajos t where t.id = trabajo_id
          and (t.empresario_id = auth.uid() or t.fde_id = auth.uid())));
create policy evento_crear on public.eventos_trabajo for insert with check (
  exists (select 1 from public.trabajos t where t.id = trabajo_id
          and (t.empresario_id = auth.uid() or t.fde_id = auth.uid())));

-- Avisos: solo el destinatario.
create policy aviso_propio on public.avisos for select using (destinatario_id = auth.uid());
create policy aviso_resolver on public.avisos for update
  using (destinatario_id = auth.uid()) with check (destinatario_id = auth.uid());

-- Dispositivos y códigos: solo el dueño (el FDE de escritorio crea sus códigos).
create policy dispositivo_propio on public.dispositivos for all
  using (usuario_id = auth.uid()) with check (usuario_id = auth.uid());
create policy codigo_propio on public.codigos_vinculacion for insert
  with check (usuario_id = auth.uid() and public.mi_rol() = 'fde');
create policy codigo_ver on public.codigos_vinculacion for select using (usuario_id = auth.uid());

-- Avisos en tiempo real.
alter publication supabase_realtime add table public.avisos;

-- Audios privados: carpeta con el id del empresario; solo él los ve y los borra.
insert into storage.buckets (id, name, public) values ('audios', 'audios', false);
create policy audio_propio on storage.objects for all to authenticated
  using (bucket_id = 'audios' and (storage.foldername(name))[1] = auth.uid()::text)
  with check (bucket_id = 'audios' and (storage.foldername(name))[1] = auth.uid()::text);

-- Para volver a un FDE a una persona (hacerlo a mano, nunca desde la app):
--   update public.perfiles set rol = 'fde' where id = '<uuid del usuario>';
