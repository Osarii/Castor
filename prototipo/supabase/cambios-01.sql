-- Quimera · cambio aditivo 01 (opcional, aplicar en SQL Editor después de esquema.sql).
-- Permite que un FDE lea la línea de tiempo de trabajos abiertos (aún sin fde_id) antes de aceptarlos.

create policy evento_fde_ve_abiertos on public.eventos_trabajo for select using (
  public.mi_rol() = 'fde' and exists (
    select 1 from public.trabajos t
    where t.id = trabajo_id and t.fde_id is null
  )
);
