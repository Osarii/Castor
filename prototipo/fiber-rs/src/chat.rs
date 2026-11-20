//! Clasificador determinista de mensajes de chat sin modelo (port de `server/chat.mjs`).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntencionChat {
    Estado,
    Ayuda,
    Objetivo,
}

pub fn classify(texto: &str) -> IntencionChat {
    let lower = texto.trim().to_ascii_lowercase();
    if lower.starts_with("estado") || lower.contains("status") {
        IntencionChat::Estado
    } else if lower.starts_with("ayuda") || lower == "?" || lower.starts_with("help") {
        IntencionChat::Ayuda
    } else {
        IntencionChat::Objetivo
    }
}

pub fn respond(texto: &str) -> String {
    match classify(texto) {
        IntencionChat::Estado => "Motor Fiber en Rust listo en loopback.".into(),
        IntencionChat::Ayuda => {
            "Describe el objetivo de la misión o crea un proyecto desechable para comenzar.".into()
        }
        IntencionChat::Objetivo => {
            format!("Objetivo registrado: {}", texto.trim().chars().take(200).collect::<String>())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clasifica_intenciones_basicas_sin_modelo() {
        assert_eq!(classify("estado actual"), IntencionChat::Estado);
        assert_eq!(classify("ayuda"), IntencionChat::Ayuda);
        assert_eq!(classify("Construir módulo de caja"), IntencionChat::Objetivo);
        assert!(respond("Construir módulo de caja").contains("Objetivo registrado"));
    }
}
