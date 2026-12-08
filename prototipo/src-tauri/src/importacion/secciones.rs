use serde::{
    Deserialize, Serialize,
    de::{MapAccess, SeqAccess, Visitor},
};

#[derive(Deserialize, Serialize)]
pub(super) struct Seccion {
    pub titulo: Option<String>,
    pub puntos: Vec<String>,
    pub comandos: Vec<String>,
}

#[derive(Default)]
pub(super) enum Texto {
    #[default]
    Vacio,
    Linea(String),
    Lista(Vec<Texto>),
    Objeto(Vec<(String, Texto)>),
}

impl<'de> Deserialize<'de> for Texto {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Ordenado;

        impl<'de> Visitor<'de> for Ordenado {
            type Value = Texto;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("texto, lista u objeto")
            }

            fn visit_unit<E: serde::de::Error>(self) -> Result<Texto, E> {
                Ok(Texto::Vacio)
            }

            fn visit_str<E: serde::de::Error>(self, valor: &str) -> Result<Texto, E> {
                Ok(Texto::Linea(valor.trim().into()))
            }

            fn visit_bool<E: serde::de::Error>(self, valor: bool) -> Result<Texto, E> {
                Ok(Texto::Linea(valor.to_string()))
            }

            fn visit_i64<E: serde::de::Error>(self, valor: i64) -> Result<Texto, E> {
                Ok(Texto::Linea(valor.to_string()))
            }

            fn visit_u64<E: serde::de::Error>(self, valor: u64) -> Result<Texto, E> {
                Ok(Texto::Linea(valor.to_string()))
            }

            fn visit_f64<E: serde::de::Error>(self, valor: f64) -> Result<Texto, E> {
                Ok(Texto::Linea(valor.to_string()))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut entrada: A) -> Result<Texto, A::Error> {
                let mut lista = Vec::new();
                while let Some(valor) = entrada.next_element()? {
                    lista.push(valor);
                }
                Ok(Texto::Lista(lista))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut entrada: A) -> Result<Texto, A::Error> {
                let mut objeto = Vec::new();
                while let Some(par) = entrada.next_entry()? {
                    objeto.push(par);
                }
                Ok(Texto::Objeto(objeto))
            }
        }

        d.deserialize_any(Ordenado)
    }
}

fn titulo(clave: &str) -> String {
    let palabras = clave.replace('_', " ");
    palabras
        .split_whitespace()
        .enumerate()
        .map(|(i, palabra)| match palabra.to_ascii_lowercase().as_str() {
            "api" | "ui" | "cli" | "sql" => palabra.to_ascii_uppercase(),
            _ if i == 0 => {
                let mut letras = palabra.chars();
                letras.next().unwrap().to_uppercase().to_string() + letras.as_str()
            }
            _ => palabra.into(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn es_comando(linea: &str) -> bool {
    let ejecutable = linea.split_whitespace().next().unwrap_or_default();
    matches!(ejecutable, "pytest" | "python" | "python3")
        || (ejecutable != linea
            && matches!(
                ejecutable,
                "npm"
                    | "npx"
                    | "bun"
                    | "bunx"
                    | "cargo"
                    | "pnpm"
                    | "yarn"
                    | "node"
                    | "make"
                    | "deno"
                    | "docker"
                    | "uv"
                    | "pip"
                    | "pip3"
                    | "cd"
            ))
        || (ejecutable == "go" && linea.split_whitespace().nth(1) == Some("test"))
}

fn clave_comandos(clave: &str) -> bool {
    matches!(
        clave.trim().to_ascii_lowercase().as_str(),
        "comandos" | "commands" | "scripts"
    )
}

fn seccion(titulo: Option<String>, texto: &str, solo_comandos: bool) -> Seccion {
    let (comandos, puntos) = texto
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .partition(|s| solo_comandos || es_comando(s));
    Seccion {
        titulo,
        puntos,
        comandos,
    }
}

impl Texto {
    pub fn texto_libre(&self) -> String {
        match self {
            Self::Vacio => String::new(),
            Self::Linea(s) => s.clone(),
            Self::Lista(lista) => lista
                .iter()
                .map(Self::texto_libre)
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("\n"),
            Self::Objeto(objeto) => objeto
                .iter()
                .map(|(k, v)| (k.replace('_', " "), v.texto_libre()))
                .filter(|(_, v)| !v.is_empty())
                .map(|(k, v)| {
                    if v.contains('\n') {
                        format!("{k}:\n{v}")
                    } else {
                        format!("{k}: {v}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }

    pub fn detalle(&self) -> Vec<Seccion> {
        let mut secciones = Vec::new();
        if matches!(self, Self::Objeto(_) | Self::Lista(_)) {
            self.agregar_secciones(None, false, &mut secciones);
        }
        secciones
    }

    fn agregar_secciones(&self, padre: Option<&str>, comandos: bool, secciones: &mut Vec<Seccion>) {
        if let Self::Objeto(objeto) = self {
            for (clave, valor) in objeto {
                let nombre = titulo(clave);
                let nombre = match (padre, nombre.is_empty()) {
                    (Some(padre), false) => Some(format!("{padre} · {nombre}")),
                    (_, false) => Some(nombre),
                    (_, true) => padre.map(str::to_owned),
                };
                valor.agregar_secciones(
                    nombre.as_deref(),
                    comandos || clave_comandos(clave),
                    secciones,
                );
            }
        } else {
            let seccion = seccion(padre.map(str::to_owned), &self.texto_libre(), comandos);
            if !seccion.puntos.is_empty() || !seccion.comandos.is_empty() {
                secciones.push(seccion);
            }
        }
    }
}
