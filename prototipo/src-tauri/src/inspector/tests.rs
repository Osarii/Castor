use super::*;
use std::path::PathBuf;
struct Temporal(PathBuf);
impl Temporal {
    fn nuevo() -> Self { let path = std::env::temp_dir().join(format!("quimera-inspector-{}", uuid::Uuid::new_v4())); fs::create_dir(&path).unwrap(); Self(path) }
}
impl Drop for Temporal { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

#[test]
fn limita_rutas_secretos_tamano_y_binarios() {
    let tmp = Temporal::nuevo();
    let root = fs::canonicalize(&tmp.0).unwrap();
    fs::write(root.join("codigo.ts"), "const a = 1;").unwrap();
    assert_eq!(contenido(&root, "codigo.ts").unwrap(), "const a = 1;");
    let entradas = directorio::listar(&root, "", 301).unwrap();
    assert!(entradas.iter().any(|e| e.nombre == "codigo.ts"));
    for ruta in ["../fuera", "/etc/passwd", ".env", "a/.env.local", ".ssh/id_rsa", "auth.json", "certificado.pem", ".git/config"] { assert!(rutas::resolver(&root, ruta, true).is_err(), "{ruta}"); }
    fs::write(root.join("binario"), b"a\0b").unwrap();
    assert!(contenido(&root, "binario").unwrap_err().contains("binario"));
    fs::write(root.join("grande"), vec![b'a'; MAX_ARCHIVO + 1]).unwrap();
    assert!(contenido(&root, "grande").is_err());
    fs::write(root.join("utf8"), [0xff, 0xfe]).unwrap();
    assert!(contenido(&root, "utf8").is_err());
    fs::write(root.join("llave.txt"), "-----BEGIN RSA PRIVATE KEY-----").unwrap();
    assert!(contenido(&root, "llave.txt").is_err());
    assert!(rutas::resolver(&root, "borrado.ts", true).is_ok());
    assert!(rutas::resolver(&root, "borrado.ts", false).is_err());
}

#[cfg(unix)]
#[test]
fn bloquea_enlaces_interiores_exteriores_y_padres_de_borrados() {
    use std::os::unix::fs::symlink;
    let tmp = Temporal::nuevo(); let fuera = Temporal::nuevo();
    fs::write(fuera.0.join("fuera"), "no leer").unwrap();
    fs::write(tmp.0.join(".env"), "no leer").unwrap();
    fs::write(tmp.0.join("normal"), "interior").unwrap();
    symlink(&fuera.0, tmp.0.join("escape")).unwrap();
    symlink(tmp.0.join(".env"), tmp.0.join("oculto")).unwrap();
    symlink(tmp.0.join("normal"), tmp.0.join("enlace")).unwrap();
    let root = fs::canonicalize(&tmp.0).unwrap();
    for ruta in ["escape/fuera", "escape/borrado", "oculto", "enlace"] { assert!(rutas::resolver(&root, ruta, true).is_err(), "{ruta}"); }
    assert!(lectura::abrir(&root, "escape/fuera", false).is_err());
    assert!(directorio::listar(&root, "escape", 301).is_err());
}

#[test]
fn no_lee_cambios_de_un_repositorio_padre() {
    let tmp = Temporal::nuevo();
    fs::create_dir(tmp.0.join("subcarpeta")).unwrap();
    let status = std::process::Command::new("git").args(["init", "--quiet"]).current_dir(&tmp.0).status().unwrap();
    assert!(status.success());
    assert!(git::validar(&tmp.0.join("subcarpeta")).is_err());
    fs::write(tmp.0.join("nuevo.ts"), "const nuevo = true;\n").unwrap();
    assert_eq!(parche(&fs::canonicalize(&tmp.0).unwrap(), "nuevo.ts", false).unwrap()[0].contenido, "const nuevo = true;");
    fs::write(tmp.0.join("extenso.ts"), "linea\n".repeat(MAX_LINEAS_DIFF + 1)).unwrap();
    assert!(parche(&fs::canonicalize(&tmp.0).unwrap(), "extenso.ts", false).unwrap_err().contains("1200"));
}
