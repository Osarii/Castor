const SERVICIO: &str = "castor";
const USUARIO: &str = "fde";

fn entrada() -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICIO, USUARIO).map_err(|e| e.to_string())
}

pub fn leer() -> Result<Option<String>, String> {
    match entrada()?.get_password() {
        Ok(token) => Ok(Some(token)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

pub fn guardar(token: &str) -> Result<(), String> {
    if token.trim().is_empty() {
        return Err("El token no puede estar vacío".into());
    }
    entrada()?.set_password(token).map_err(|e| e.to_string())
}

pub fn borrar() -> Result<(), String> {
    match entrada()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}
