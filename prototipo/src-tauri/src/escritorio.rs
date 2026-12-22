use tauri::{
    AppHandle, Emitter, Manager, Window,
    menu::{AboutMetadata, Menu, MenuItem, PredefinedMenuItem as Sistema, Submenu},
};

use std::sync::Mutex;
use tauri_plugin_window_state::StateFlags;

pub const ESTADO_VENTANAS: StateFlags = StateFlags::all()
    .difference(StateFlags::VISIBLE.union(StateFlags::DECORATIONS));

#[derive(Default)]
pub struct PanelRapido(Mutex<Option<serde_json::Value>>);

const COMANDOS: &str = include_str!("../../src/lib/shell/comandosEscritorio.json");
/// Recibe la ventana y no su vista: con la página de Diseño encima, «main» tiene más de una.
pub fn mostrar(ventana: &Window) -> tauri::Result<()> {
    ventana.unminimize()?;
    ventana.show()?;
    ventana.set_focus()
}

fn acelerador(atajo: &str) -> Option<&str> {
    if atajo == "Ctrl+Super+S" && !cfg!(target_os = "macos") {
        return Some("Ctrl+Shift+S");
    }
    (!atajo.is_empty()).then_some(atajo)
}

#[tauri::command]
pub async fn escritorio_edicion(app: AppHandle, editando: bool) -> Result<(), String> {
    let Some(menu) = app.menu() else {
        return Ok(());
    };
    let comandos: Vec<[String; 4]> = serde_json::from_str(COMANDOS).map_err(|e| e.to_string())?;
    for [grupo, id, _, atajo] in comandos {
        if atajo.is_empty() || ["buscar", "buscar-vista", "ajustes", "atras"].contains(&id.as_str()) {
            continue;
        }
        if let Some(tauri::menu::MenuItemKind::Submenu(submenu)) = menu.get(&grupo) {
            if let Some(tauri::menu::MenuItemKind::MenuItem(item)) = submenu.get(&id) {
                item.set_accelerator(if editando { None } else { acelerador(&atajo) })
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

pub fn menu(app: &AppHandle) -> tauri::Result<()> {
    let comandos: Vec<[String; 4]> = serde_json::from_str(COMANDOS).expect("Registro de comandos");
    let menu = Menu::new(app)?;
    for grupo in [
        "Quimera", "Archivo", "Edición", "Ver", "Ir", "Fase", "Ventana", "Ayuda",
    ] {
        let submenu = Submenu::with_id(app, grupo, grupo, true)?;
        match grupo {
            "Quimera" => submenu.append(&Sistema::about(
                app,
                Some("Acerca de Quimera"),
                Some(AboutMetadata {
                    icon: Some(tauri::image::Image::from_bytes(include_bytes!(
                        "../icons/128x128@2x.png"
                    ))?),
                    ..Default::default()
                }),
            )?)?,
            "Edición" => submenu.append_items(&[
                &Sistema::undo(app, Some("Deshacer"))?,
                &Sistema::redo(app, Some("Rehacer"))?,
                &Sistema::separator(app)?,
                &Sistema::cut(app, Some("Cortar"))?,
                &Sistema::copy(app, Some("Copiar"))?,
                &Sistema::paste(app, Some("Pegar"))?,
                &Sistema::select_all(app, Some("Seleccionar todo"))?,
                &Sistema::separator(app)?,
            ])?,
            _ => (),
        }
        for [_, id, nombre, atajo] in comandos.iter().filter(|c| c[0] == grupo) {
            submenu.append(&MenuItem::with_id(
                app,
                id,
                nombre,
                grupo != "Fase",
                acelerador(atajo),
            )?)?;
        }
        match grupo {
            "Quimera" => submenu.append_items(&[
                &Sistema::separator(app)?,
                &Sistema::hide(app, Some("Ocultar Quimera"))?,
                &Sistema::quit(app, Some("Salir de Quimera"))?,
            ])?,
            "Ventana" => submenu.append_items(&[
                &Sistema::separator(app)?,
                &Sistema::minimize(app, Some("Minimizar"))?,
                &Sistema::maximize(app, Some("Ampliar"))?,
                &Sistema::close_window(app, Some("Cerrar ventana"))?,
                &Sistema::bring_all_to_front(app, Some("Traer todas al frente"))?,
            ])?,
            _ => (),
        }
        menu.append(&submenu)?;
        #[cfg(target_os = "macos")]
        match grupo {
            "Ventana" => submenu.set_as_windows_menu_for_nsapp()?,
            "Ayuda" => submenu.set_as_help_menu_for_nsapp()?,
            _ => (),
        }
    }
    app.set_menu(menu)?;
    app.on_menu_event(move |app, evento| {
        let id = evento.id().as_ref();
        let Some([grupo, _, _, _]) = comandos.iter().find(|c| c[1] == id) else {
            return;
        };
        let Some(ventana) = app.get_window("main") else {
            return;
        };
        if grupo == "Fase" && !ventana.is_focused().unwrap_or(false) {
            return;
        }
        if !ventana.is_focused().unwrap_or(false) {
            let _ = mostrar(&ventana);
        }
        let _ = ventana.emit("escritorio:comando", id);
    });
    Ok(())
}

#[tauri::command]
pub async fn escritorio_fases(app: AppHandle, habilitadas: Vec<String>) -> Result<(), String> {
    if let Some(tauri::menu::MenuItemKind::Submenu(fases)) = app.menu().and_then(|m| m.get("Fase"))
    {
        for item in fases.items().map_err(|e| e.to_string())? {
            if let tauri::menu::MenuItemKind::MenuItem(item) = item {
                item.set_enabled(habilitadas.iter().any(|id| id == item.id().as_ref()))
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use tauri::WebviewUrl;
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
    use tauri_nspanel::{ManagerExt, PanelBuilder, PanelLevel, tauri_panel};
    use tauri_plugin_positioner::{Position, WindowExt};

    tauri_panel! {
        panel!(PanelQuimera {
            config: { can_become_key_window: true, is_floating_panel: true }
        })
    }

    fn alternar(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
        let panel = match app.get_webview_panel("panel-rapido") {
            Ok(panel) => panel,
            Err(_) => PanelBuilder::<_, PanelQuimera>::new(app, "panel-rapido")
                .url(WebviewUrl::App("index.html?ventana=panel-rapido".into()))
                .level(PanelLevel::Floating)
                .size(tauri::Size::Logical(tauri::LogicalSize::new(320., 320.)))
                .no_activate(true)
                .hides_on_deactivate(true)
                .with_window(|w| {
                    #[cfg(debug_assertions)]
                    let w = crate::prueba_ui::perfil(w);
                    w.visible(false)
                        .focused(false)
                        .decorations(false)
                        .resizable(false)
                })
                .build()?,
        };
        if panel.is_visible() {
            panel.hide();
        } else if let Some(ventana) = app.get_webview_window("panel-rapido") {
            ventana
                .as_ref()
                .window()
                .move_window_constrained(Position::TrayBottomCenter)?;
            panel.show();
        }
        Ok(())
    }

    pub fn tray(app: &AppHandle) -> tauri::Result<()> {
        TrayIconBuilder::with_id("quimera")
            .icon(tauri::image::Image::from_bytes(include_bytes!(
                "../icons/barra-menu/quimera-menubarTemplate@2x.png"
            ))?)
            .icon_as_template(true)
            .title("Quimera")
            .tooltip("Quimera")
            .on_tray_icon_event(|tray, evento| {
                tauri_plugin_positioner::on_tray_event(tray.app_handle(), &evento);
                if matches!(
                    evento,
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    }
                ) {
                    if let Err(error) = alternar(tray.app_handle()) {
                        log::warn!("Panel de Quimera: {error}");
                    }
                }
            })
            .build(app)?;
        Ok(())
    }
}

#[tauri::command]
pub fn escritorio_tray(
    app: AppHandle,
    estado: tauri::State<'_, PanelRapido>,
    pendientes: Option<usize>,
    agentes: Option<usize>,
    resumen: Option<serde_json::Value>,
) -> Result<(), String> {
    *estado.0.lock().map_err(|e| e.to_string())? = resumen;
    if let Some(panel) = app.get_webview_window("panel-rapido") {
        let _ = panel.emit("escritorio:resumen", ());
    }
    #[cfg(target_os = "macos")]
    if let Some(tray) = app.tray_by_id("quimera") {
        let texto = match (pendientes, agentes) {
            (Some(p), Some(a)) => format!("{p} · {a}"),
            (Some(p), None) => format!("{p} · —"),
            _ => "Quimera".into(),
        };
        tray.set_title(Some(texto)).map_err(|e| e.to_string())?;
        tray.set_tooltip(Some("Quimera · decisiones pendientes y agentes trabajando"))
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (app, pendientes, agentes);
    Ok(())
}

#[tauri::command]
pub fn escritorio_panel(
    estado: tauri::State<'_, PanelRapido>,
) -> Result<Option<serde_json::Value>, String> {
    estado
        .0
        .lock()
        .map(|valor| valor.clone())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn escritorio_cerrar_panel(app: AppHandle) {
    #[cfg(target_os = "macos")]
    {
        use tauri_nspanel::ManagerExt;
        if let Ok(panel) = app.get_webview_panel("panel-rapido") {
            panel.hide();
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}

#[tauri::command]
pub fn escritorio_decision(app: AppHandle, id: Option<String>) -> Result<(), String> {
    escritorio_cerrar_panel(app.clone());
    let ventana = app
        .get_window("main")
        .ok_or("La ventana principal no está disponible")?;
    mostrar(&ventana).map_err(|e| e.to_string())?;
    if let Some(id) = id {
        ventana
            .emit("escritorio:decision", id)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn escritorio_transparencia_reducida() -> bool {
    #[cfg(target_os = "macos")]
    {
        use tauri_nspanel::objc2_app_kit::NSWorkspace;
        NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceTransparency()
    }
    #[cfg(not(target_os = "macos"))]
    false
}

#[tauri::command]
pub async fn escritorio_worktree(
    repo: String,
    rama: Option<String>,
) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let raiz = std::path::Path::new(&repo);
        if !raiz.is_dir() || !raiz.is_absolute() {
            return Ok(None);
        }
        let salida =
            fiber_rs::safe_git::git_seguro_crudo(raiz, &["worktree", "list", "--porcelain", "-z"])?;
        let referencia = rama
            .as_deref()
            .map(|rama| format!("branch refs/heads/{rama}"));
        Ok(salida.split("\0\0").find_map(|registro| {
            let mut campos = registro.split('\0');
            let ruta = campos.next()?.strip_prefix("worktree ")?;
            if referencia
                .as_ref()
                .is_none_or(|rama| campos.any(|c| c == rama))
            {
                Some(ruta.to_owned())
            } else {
                None
            }
        }))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn escritorio_ir(app: AppHandle, destino: serde_json::Value) -> Result<(), String> {
    let ventana = app
        .get_window("main")
        .ok_or("La ventana principal no está disponible")?;
    mostrar(&ventana).map_err(|e| e.to_string())?;
    ventana
        .emit("escritorio:ir", destino)
        .map_err(|e| e.to_string())
}

pub fn admite_comando(etiqueta: &str, comando: &str) -> bool {
    match etiqueta {
        "main" => true,
        "panel-rapido" => matches!(
            comando,
            "escritorio_panel" | "escritorio_decision" | "escritorio_cerrar_panel"
        ),
        _ => false,
    }
}

pub fn configurar(app: &AppHandle) -> tauri::Result<()> {
    menu(app)?;
    #[cfg(target_os = "macos")]
    mac::tray(app)?;
    if let Some(ventana) = app.get_window("main") {
        ventana.show()?;
    }
    Ok(())
}
