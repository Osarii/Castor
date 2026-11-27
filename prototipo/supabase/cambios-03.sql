-- Quimera · cambio aditivo 03 (aplicar en SQL Editor después de esquema.sql).

-- La lista de estados admite pausado sin depender de haber aplicado cambios-02.
alter table public.trabajos drop constraint if exists trabajos_estado_check;
alter table public.trabajos add constraint trabajos_estado_check
  check (estado in ('recibido', 'revision', 'propuesta', 'aceptado', 'en_marcha', 'pausado', 'terminado'));

-- El cliente no puede cambiar reparaciones, pausar ni modificar la identidad o creación del trabajo.
create or replace function public.guardar_trabajo()
returns trigger
language plpgsql
security definer
set search_path = public
as $$
declare
  usuario uuid := auth.uid();
  rol_usuario text;
begin
  -- Las operaciones del servidor con service role pasan sin estas restricciones.
  if usuario is null then
    return new;
  end if;

  -- Nadie con sesión puede alterar el contador de reparaciones desde el cliente.
  if new.reparaciones is distinct from old.reparaciones then
    raise exception 'El contador de reparaciones solo puede cambiar desde el servidor.';
  end if;
  -- La pausa la establece el servidor cuando termina el flujo de reparación.
  if new.estado = 'pausado' and old.estado is distinct from 'pausado' then
    raise exception 'Solo el servidor puede pausar un trabajo.';
  end if;
  -- Estos datos son de control y no se editan desde una sesión de usuario.
  if new.empresario_id is distinct from old.empresario_id
     or new.creado is distinct from old.creado then
    raise exception 'No puedes cambiar el empresario ni la fecha de creación del trabajo.';
  end if;
  -- Un FDE puede tomar un trabajo abierto, asignándoselo a sí mismo una sola vez.
  if new.fde_id is distinct from old.fde_id
     and not (old.fde_id is null and new.fde_id = usuario
              and old.estado = 'recibido' and new.estado in (old.estado, 'revision')
              and new.titulo is not distinct from old.titulo
              and new.resumen is not distinct from old.resumen) then
    raise exception 'No puedes cambiar la asignación de este trabajo.';
  end if;

  rol_usuario := public.mi_rol();
  if rol_usuario = 'empresario' and old.empresario_id = usuario then
    -- El empresario solo acepta propuestas y edita título y resumen mientras el trabajo se recibe.
    if old.estado = 'propuesta' and new.estado = 'aceptado'
       and new.titulo is not distinct from old.titulo
       and new.resumen is not distinct from old.resumen
       and new.fde_id is not distinct from old.fde_id then
      return new;
    end if;
    if old.estado = 'recibido' and new.estado is not distinct from old.estado
       and (new.titulo is distinct from old.titulo or new.resumen is distinct from old.resumen)
       and new.fde_id is not distinct from old.fde_id then
      return new;
    end if;
    raise exception 'El empresario solo puede editar título y resumen al recibir el trabajo, o aceptar una propuesta.';
  end if;

  if rol_usuario = 'fde' and (old.fde_id = usuario or (old.fde_id is null and new.fde_id = usuario)) then
    -- La única reanudación permitida es la de un trabajo pausado por su FDE asignado; el servidor reinicia reparaciones a 0.
    if old.estado = 'pausado' and new.estado = 'en_marcha'
       and old.fde_id = usuario
       and new.titulo is not distinct from old.titulo
       and new.resumen is not distinct from old.resumen
       and new.fde_id is not distinct from old.fde_id then
      raise exception 'La reanudación debe ejecutarse desde el servidor para reiniciar las reparaciones.';
    end if;
    -- El FDE avanza recibido → revisión → propuesta.
    if (old.estado = 'recibido' and new.estado = 'revision'
        or old.estado = 'revision' and new.estado = 'propuesta')
       and new.titulo is not distinct from old.titulo
       and new.resumen is not distinct from old.resumen
       and new.fde_id is not distinct from old.fde_id then
      return new;
    end if;
    -- Si toma un trabajo abierto, el FDE puede asignárselo y moverlo a revisión en la misma actualización.
    if old.fde_id is null and new.fde_id = usuario
       and old.estado = 'recibido' and new.estado = 'revision'
       and new.titulo is not distinct from old.titulo
       and new.resumen is not distinct from old.resumen then
      return new;
    end if;
    -- El FDE avanza aceptado → en marcha → terminado.
    if (old.estado = 'aceptado' and new.estado = 'en_marcha'
        or old.estado = 'en_marcha' and new.estado = 'terminado')
       and new.titulo is not distinct from old.titulo
       and new.resumen is not distinct from old.resumen
       and new.fde_id is not distinct from old.fde_id
       then
      return new;
    end if;
    -- Asignarse sin avanzar solo admite actualizar la relación del trabajo abierto.
    if old.fde_id is null and new.fde_id = usuario
       and new.estado is not distinct from old.estado
       and new.titulo is not distinct from old.titulo
       and new.resumen is not distinct from old.resumen then
      return new;
    end if;
    raise exception 'El FDE solo puede asignarse trabajos abiertos y avanzar por las etapas permitidas.';
  end if;

  raise exception 'No tienes permiso para modificar este trabajo.';
end $$;

-- La guarda revisa todas las columnas en cada actualización autenticada.
drop trigger if exists guardar_trabajo on public.trabajos;
create trigger guardar_trabajo
  before update on public.trabajos
  for each row execute function public.guardar_trabajo();

-- El aviso nace al cambiar a pausado, sin consultar ni modificar el contador.
create or replace function public.avisar_trabajo_pausado()
returns trigger
language plpgsql
security definer
set search_path = public
as $$
begin
  -- Sin FDE asignado no hay destinatario válido para el aviso.
  if new.fde_id is not null then
    -- La clave de conflicto evita avisos repetidos para el mismo trabajo y tipo.
    insert into public.avisos (destinatario_id, trabajo_id, tipo, titulo, detalle)
    select new.fde_id, new.id, 'reparaciones',
           'Se agotaron las 3 reparaciones, necesito que decidas',
           format('El trabajo «%s» se detuvo después de agotar las 3 reparaciones automáticas.', new.titulo)
    where not exists (
      select 1 from public.avisos a
      where a.trabajo_id = new.id and a.tipo = 'reparaciones'
    );
  end if;
  return new;
end $$;

-- Se avisa únicamente en la transición hacia pausado, no por cambios al contador.
drop trigger if exists antes_de_pausar_por_reparaciones on public.trabajos;
drop trigger if exists avisar_trabajo_pausado on public.trabajos;
create trigger avisar_trabajo_pausado
  after update of estado on public.trabajos
  for each row
  when (old.estado is distinct from 'pausado' and new.estado = 'pausado')
  execute function public.avisar_trabajo_pausado();

-- Pruebas manuales para SQL Editor (reemplazar UUID y ejecutar en una transacción con rol autenticado):
-- Debe pasar: FDE asignado, UPDATE trabajos SET estado = 'revision' WHERE id = '<uuid>'; con estado previo recibido.
-- Debe pasar: FDE asignado, UPDATE trabajos SET estado = 'propuesta' WHERE id = '<uuid>'; con estado previo revision.
-- Debe pasar: empresario, UPDATE trabajos SET estado = 'aceptado' WHERE id = '<uuid>'; con estado previo propuesta.
-- Debe pasar: FDE asignado, UPDATE trabajos SET estado = 'en_marcha' WHERE id = '<uuid>'; con estado previo aceptado.
-- Debe pasar: FDE asignado, UPDATE trabajos SET estado = 'terminado' WHERE id = '<uuid>'; con estado previo en_marcha.
-- Debe pasar: empresario, UPDATE trabajos SET titulo = 'Título corregido' WHERE id = '<uuid>'; con estado recibido.
-- Debe fallar: cualquier sesión, UPDATE trabajos SET reparaciones = 0 WHERE id = '<uuid>'.
-- Debe fallar: cualquier sesión, UPDATE trabajos SET estado = 'pausado' WHERE id = '<uuid>'.
-- Debe fallar: FDE, UPDATE trabajos SET estado = 'revision' WHERE id = '<uuid>'; con estado previo propuesta.
-- Debe fallar: FDE, UPDATE trabajos SET empresario_id = auth.uid() WHERE id = '<uuid>'.
-- Debe fallar: empresario, UPDATE trabajos SET resumen = 'Cambio' WHERE id = '<uuid>'; con estado distinto de recibido.
-- Debe ejecutarse desde servidor: reanudar pausado a en_marcha y establecer reparaciones = 0 en la misma operación.

-- Altas desde un cliente: el contador empieza en 0 y el estado inicial es 'recibido'
-- (empresario) o 'revision' (FDE que crea y atiende el trabajo). 'aceptado' y 'pausado' no nacen así.
create or replace function public.guardar_trabajo_nuevo()
returns trigger
language plpgsql
security definer
set search_path = public
as $$
begin
  if auth.uid() is null then
    return new;
  end if;
  if new.reparaciones <> 0 then
    raise exception 'Un trabajo nuevo empieza con 0 reparaciones.';
  end if;
  if public.mi_rol() = 'fde' and new.fde_id = auth.uid() and new.estado in ('recibido', 'revision') then
    return new;
  end if;
  if new.estado = 'recibido' and new.fde_id is null then
    return new;
  end if;
  raise exception 'Estado inicial no permitido para un trabajo nuevo.';
end $$;

drop trigger if exists guardar_trabajo_nuevo on public.trabajos;
create trigger guardar_trabajo_nuevo
  before insert on public.trabajos
  for each row execute function public.guardar_trabajo_nuevo();
