-- Bitácora global: los clientes autenticados no deben leer eventos de otros usuarios.
-- Aplicar después de cambios-11-iso.sql. Esta migración se entrega sin ejecutar.
drop policy if exists auditoria_seguridad_fde_ve on public.auditoria_seguridad;
revoke select on public.auditoria_seguridad from anon, authenticated;
