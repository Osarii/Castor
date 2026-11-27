-- Quimera · cambio 06 (aplicar en SQL Editor después de cambios-05). Puente con Fiber.
-- Un «lanzamiento» es la orden de correr una misión de Fiber para un trabajo.
-- El FDE asignado lo crea desde la app; el servicio puente (service role, en la Mac) lo toma,
-- lo ejecuta en Fiber y escribe estado y resultado. El cliente nunca actualiza ni borra.
create table if not exists public.lanzamientos (
  id uuid primary key default gen_random_uuid(),
  trabajo_id uuid not null references public.trabajos(id) on delete cascade,
  fde_id uuid not null references public.perfiles(id) on delete cascade,
  origen text not null default 'trabajo' check (origen in ('trabajo', 'proyecto_propio')),
  objetivo text not null check (char_length(objetivo) between 1 and 1200),
  estado text not null default 'pendiente'
    check (estado in ('pendiente', 'tomado', 'en_curso', 'verificado', 'fallido', 'cancelado')),
  run_id text,
  resultado jsonb not null default '{}'::jsonb,
  error text,
  creado timestamptz not null default now(),
  actualizado timestamptz not null default now()
);

-- Solo un lanzamiento activo por trabajo.
create unique index if not exists lanzamiento_activo_unico on public.lanzamientos (trabajo_id)
  where estado in ('pendiente', 'tomado', 'en_curso');

alter table public.lanzamientos enable row level security;

create policy lanzamiento_fde_ve on public.lanzamientos for select using (fde_id = auth.uid());
create policy lanzamiento_fde_crea on public.lanzamientos for insert with check (
  fde_id = auth.uid()
  and estado = 'pendiente'
  and exists (select 1 from public.trabajos t where t.id = trabajo_id and t.fde_id = auth.uid())
);
-- El escritorio del FDE asignado publica el progreso de su propia misión.
create policy lanzamiento_fde_actualiza on public.lanzamientos for update
  using (fde_id = auth.uid() and exists (
    select 1 from public.trabajos t where t.id = trabajo_id and t.fde_id = auth.uid()
  ))
  with check (fde_id = auth.uid() and exists (
    select 1 from public.trabajos t where t.id = trabajo_id and t.fde_id = auth.uid()
  ));

create or replace function public.tocar_lanzamiento() returns trigger
language plpgsql as $$
begin new.actualizado := now(); return new; end $$;
drop trigger if exists lanzamiento_actualizado on public.lanzamientos;
create trigger lanzamiento_actualizado before update on public.lanzamientos
  for each row execute function public.tocar_lanzamiento();
