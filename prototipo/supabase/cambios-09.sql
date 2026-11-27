-- Quimera · cambio 09 (aplicar en SQL Editor después de cambios-08).
-- Soporte para formulario y portal público de reportes «Escucha»:
-- control persistente de ritmo por origen y configuración de FDE receptor.

-- 1. Tabla de control de ritmo (rate limiting) por origen/IP
create table if not exists public.escucha_limites_origen (
  origen text primary key,
  intentos integer not null default 1,
  primera_peticion timestamptz not null default now(),
  ultima_peticion timestamptz not null default now()
);

create index if not exists idx_escucha_limites_ultima on public.escucha_limites_origen (ultima_peticion);

-- Procedimiento atómico para verificar y registrar intentos de envío público.
-- Devuelve true si la petición está dentro del límite permitido, o false si excede.
create or replace function public.verificar_y_registrar_limite_escucha(
  p_origen text,
  p_max_intentos integer default 10,
  p_ventana_seg integer default 600
)
returns boolean
language plpgsql
security definer
set search_path = public
as $$
declare
  v_ahora timestamptz := now();
  v_fila public.escucha_limites_origen%rowtype;
begin
  if p_origen is null or btrim(p_origen) = '' then
    p_origen := 'desconocido';
  end if;

  select * into v_fila
  from public.escucha_limites_origen
  where origen = p_origen
  for update;

  if not found then
    insert into public.escucha_limites_origen (origen, intentos, primera_peticion, ultima_peticion)
    values (p_origen, 1, v_ahora, v_ahora);
    return true;
  end if;

  -- Si la ventana ya expiró, reinicia el contador
  if v_ahora - v_fila.primera_peticion > (p_ventana_seg || ' seconds')::interval then
    update public.escucha_limites_origen
    set intentos = 1,
        primera_peticion = v_ahora,
        ultima_peticion = v_ahora
    where origen = p_origen;
    return true;
  end if;

  -- Si aún está dentro de la ventana y superó el límite
  if v_fila.intentos >= p_max_intentos then
    update public.escucha_limites_origen
    set ultima_peticion = v_ahora
    where origen = p_origen;
    return false;
  end if;

  -- Dentro de la ventana y con cupo disponible
  update public.escucha_limites_origen
  set intentos = intentos + 1,
      ultima_peticion = v_ahora
  where origen = p_origen;

  return true;
end;
$$;

revoke all on function public.verificar_y_registrar_limite_escucha(text, integer, integer) from public;
grant execute on function public.verificar_y_registrar_limite_escucha(text, integer, integer) to anon, authenticated, service_role;

-- 2. Tabla de configuración del portal de Escucha (receptor FDE predeterminado y políticas)
create table if not exists public.escucha_configuracion (
  clave text primary key,
  valor text not null,
  descripcion text not null default '',
  actualizado timestamptz not null default now()
);

-- RLS en tablas auxiliares
alter table public.escucha_limites_origen enable row level security;
alter table public.escucha_configuracion enable row level security;

-- Solo FDE puede ver y editar configuración
create policy escucha_configuracion_fde_ve on public.escucha_configuracion
  for select using (
    public.mi_rol() = 'fde'
  );

create policy escucha_configuracion_fde_modifica on public.escucha_configuracion
  for all using (
    public.mi_rol() = 'fde'
  ) with check (
    public.mi_rol() = 'fde'
  );

-- Por seguridad, limites_origen solo es accesible mediante la función security definer o service_role
create policy escucha_limites_service_role on public.escucha_limites_origen
  for all using (
    auth.role() = 'service_role'
  );
