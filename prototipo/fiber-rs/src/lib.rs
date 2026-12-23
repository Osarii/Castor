//! Biblioteca principal de Fiber en Rust (port de ORCHESTOR).

pub mod agents;
pub mod rtk;
pub mod chat_nuevo;
pub mod secretos;
pub mod mensajes_cola;
pub mod turno_operador;
pub mod api;
pub mod chat;
pub mod contracts;
pub mod contratos;
pub mod cerebro;
pub mod apps;
pub mod biblioteca;

pub mod evidence;
mod generados;
pub mod datos_locales;
pub mod entrega_pr;
pub mod isolation;
pub mod live_projects;
pub mod mission;
pub mod mission_orchestration;
pub mod plantillas;
pub mod proveedor_real;
mod huella_sistema;

#[cfg(test)]
extern crate self as fiber_rs;
#[cfg(test)]
#[path = "../tests/fases_concurrentes/banco.rs"]
mod banco_escala;
#[cfg(test)]
#[path = "../tests/fases_concurrentes/banco_caidas.rs"]
mod banco_caidas;
pub mod preparacion;
pub mod dependencias_stack;
pub mod plan_stack;
pub mod provider_usage;
pub mod runner;
pub mod safe_git;
pub mod contexto_proyecto;
pub mod contexto_asistente;
pub mod vista_cambios;
pub mod actividad_corrida;
pub mod registro_fallos;
pub mod destrabador;
pub mod planificacion_fases;
pub mod requisitos_plan;
pub mod evidencia_fase;
pub mod scope_audit;
pub mod objetivo_alcance;
pub mod security;
pub mod trusted_runner;
pub mod objetivos;
pub mod permisos;
pub mod objetivos_store;
pub mod autonomia;
pub mod objetivo_resultado;
mod objetivo_presupuesto;
pub mod objetivo_fases;
pub mod objetivo_texto;
pub mod reparto_cuentas;
pub mod objetivo_carpeta;
pub mod objetivo_completar;
pub mod objetivo_reinicio;
pub mod misiones_activas;
pub mod objetivo_horario;
pub mod objetivo_division;
pub mod objetivo_reversion;
pub mod objetivo_proveedores;
mod proceso;
pub mod fase_concurrencia;
pub mod fases_git;
pub mod fases_integracion;
pub mod fases_reconciliar;
pub mod objetivo_validacion;
pub mod cuentas_agente;
pub mod despacho_real;
pub mod mcp;

mod permisos_proceso;

pub(crate) mod corrida_silencio;

mod fase_silencio;

pub mod api_cli;
pub mod registro_agentes;
pub mod api_costos;
pub mod agente_personalizado;
pub mod revision_api;
pub mod cuota_espera;
pub mod vigilia;
mod rotacion_cuentas;
pub mod cierre_proyecto;
pub mod alcance_pruebas;

pub mod arranque_proyecto;
pub mod guia_web;
pub mod avance_fase;
mod relevo_fase;
mod tablero_proyecto;
#[cfg(test)]
mod avance_fase_e2e_tests;
pub mod ahora_fase;
pub mod pregunta_fase;
pub mod hoy_resumen;
pub mod portada_hoy;
pub mod resumen_movil;
