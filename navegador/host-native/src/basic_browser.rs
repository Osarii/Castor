//! Development shell: five isolated tabs and bounded static page rendering.
use std::{
    path::PathBuf,
    process::Command,
    sync::{Arc, Mutex},
};

use quimera_browser_core::{
    basic_page::load_static_page,
    layout::PaintKind,
    navigation::NavigationId,
    network::{NetworkClient, NetworkLimits, parse_navigation_input},
    privacy::HostBlocklist,
    tabs::{HistoryAction, TabId, Tabs},
};
use slint::{ComponentHandle, ModelRc, VecModel, Weak};

use crate::{QuimeraWindow, PaintItem, TabItem};

pub fn bind(app: &QuimeraWindow) {
    let state = Arc::new(Mutex::new(Tabs::new(5)));
    let client = Arc::new(NetworkClient::new(NetworkLimits::default()).expect("HTTP client"));
    let policy = Arc::new(HostBlocklist::embedded().expect("embedded blocklist"));
    let weak = app.as_weak();
    show_active(app, &state.lock().unwrap());
    app.set_privacy_status(
        format!(
            "Solo documentos · {} dominios en lista",
            policy.rule_count()
        )
        .into(),
    );

    app.on_navigate({
        let state = state.clone();
        let client = client.clone();
        let policy = policy.clone();
        let weak = weak.clone();
        move |url| {
            let tab = state.lock().unwrap().active_id();
            start(
                &state,
                &client,
                &policy,
                &weak,
                tab,
                url.to_string(),
                HistoryAction::New,
            );
        }
    });
    app.on_open_servo({
        let weak = weak.clone();
        move |url| {
            let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
            let executable = manifest_dir
                .join("../prototipos/servo-lodge/target/debug/lodge-servo-prototype.exe");
            let result = Command::new(&executable).arg(url.as_str()).spawn();
            if let Some(app) = weak.upgrade() {
                match result {
                    Ok(_) => app.set_page_status("Ventana Servo iniciada (experimental)".into()),
                    Err(error) => app.set_page_status(
                        format!("No se pudo iniciar Servo: {error}. Compila primero el prototipo.")
                            .into(),
                    ),
                }
            }
        }
    });
    app.on_reload_page({
        let state = state.clone();
        let client = client.clone();
        let policy = policy.clone();
        let weak = weak.clone();
        move || {
            let target = {
                let guard = state.lock().unwrap();
                guard
                    .active()
                    .current_url()
                    .map(|url| (guard.active_id(), url.to_string()))
            };
            if let Some((tab, url)) = target {
                start(
                    &state,
                    &client,
                    &policy,
                    &weak,
                    tab,
                    url,
                    HistoryAction::Reload,
                );
            }
        }
    });
    app.on_go_back({
        let state = state.clone();
        let client = client.clone();
        let policy = policy.clone();
        let weak = weak.clone();
        move || go_history(&state, &client, &policy, &weak, -1)
    });
    app.on_go_forward({
        let state = state.clone();
        let client = client.clone();
        let policy = policy.clone();
        let weak = weak.clone();
        move || go_history(&state, &client, &policy, &weak, 1)
    });
    app.on_new_tab({
        let state = state.clone();
        let weak = weak.clone();
        move || {
            let mut guard = state.lock().unwrap();
            match guard.open() {
                Ok(_) => {
                    if let Some(app) = weak.upgrade() {
                        show_active(&app, &guard);
                    }
                }
                Err(error) => {
                    if let Some(app) = weak.upgrade() {
                        app.set_page_status(error.to_string().into());
                    }
                }
            }
        }
    });
    app.on_select_tab({
        let state = state.clone();
        let weak = weak.clone();
        move |id| {
            let mut guard = state.lock().unwrap();
            if let Some(tab) = guard
                .all()
                .iter()
                .find(|tab| tab.id().get() == id as u64)
                .map(|tab| tab.id())
            {
                guard.select(tab).expect("tab from current session");
                if let Some(app) = weak.upgrade() {
                    show_active(&app, &guard);
                }
            }
        }
    });
    app.on_close_tab({
        let state = state.clone();
        let weak = weak.clone();
        move || {
            let mut guard = state.lock().unwrap();
            let active = guard.active_id();
            guard.close(active).expect("active tab");
            if let Some(app) = weak.upgrade() {
                show_active(&app, &guard);
            }
        }
    });
    app.on_cancel_load({
        let state = state.clone();
        move || {
            let mut guard = state.lock().unwrap();
            guard.active_mut().cancel();
            if let Some(app) = weak.upgrade() {
                show_active(&app, &guard);
            }
        }
    });
}

fn show_active(app: &QuimeraWindow, state: &Tabs) {
    let tab = state.active();
    let items: Vec<TabItem> = state
        .all()
        .iter()
        .map(|tab| TabItem {
            id: tab.id().get() as i32,
            label: tab.label().chars().take(20).collect::<String>().into(),
        })
        .collect();
    app.set_tabs(ModelRc::new(VecModel::from(items)));
    app.set_active_tab_id(state.active_id().get() as i32);
    app.set_address(
        tab.current_url()
            .map_or("https://example.org/".into(), |url| url.to_string())
            .into(),
    );
    app.set_page_title(tab.title().into());
    app.set_page_text(tab.text().into());
    let paints: Vec<PaintItem> = tab.layout().map_or_else(Vec::new, |layout| {
        layout
            .boxes
            .iter()
            .map(|item| {
                let (text, is_text, color, font_size) = match &item.kind {
                    PaintKind::Background(color) => (String::new(), false, *color, 0),
                    PaintKind::Text {
                        content,
                        color,
                        font_size_px,
                    } => (content.clone(), true, *color, i32::from(*font_size_px)),
                };
                PaintItem {
                    x: item.x as i32,
                    y: item.y as i32,
                    width: item.width as i32,
                    height: item.height as i32,
                    text: text.into(),
                    is_text,
                    color: slint::Color::from_rgb_u8(color.0, color.1, color.2),
                    font_size,
                }
            })
            .collect()
    });
    app.set_paint_items(ModelRc::new(VecModel::from(paints)));
    app.set_document_height(tab.layout().map_or(0, |layout| layout.height.ceil() as i32));
    app.set_page_status(tab.status().into());
    app.set_is_loading(tab.loading());
}

fn go_history(
    state: &Arc<Mutex<Tabs>>,
    client: &Arc<NetworkClient>,
    policy: &Arc<HostBlocklist>,
    weak: &Weak<QuimeraWindow>,
    offset: isize,
) {
    let target = {
        let guard = state.lock().unwrap();
        guard
            .active()
            .history_target(offset)
            .map(|(index, url)| (guard.active_id(), index, url.to_string()))
    };
    if let Some((tab, index, url)) = target {
        start(
            state,
            client,
            policy,
            weak,
            tab,
            url,
            HistoryAction::History(index),
        );
    }
}

fn start(
    state: &Arc<Mutex<Tabs>>,
    client: &Arc<NetworkClient>,
    policy: &Arc<HostBlocklist>,
    weak: &Weak<QuimeraWindow>,
    tab: TabId,
    raw: String,
    action: HistoryAction,
) {
    let (id, cancellation) = {
        let mut guard = state.lock().unwrap();
        let Some(tab) = guard.get_mut(tab) else {
            return;
        };
        tab.begin()
    };
    if let Some(app) = weak.upgrade() {
        app.set_is_loading(true);
        app.set_page_status("Cargando…".into());
    }
    let client = client.clone();
    let policy = policy.clone();
    let state = state.clone();
    let weak = weak.clone();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("network runtime");
        let result = runtime.block_on(async {
            let url = parse_navigation_input(&raw)?;
            load_static_page(&client, url.as_str(), policy.as_ref(), &cancellation, 900.0).await
        });
        let _ = weak.upgrade_in_event_loop(move |app| {
            finish(&app, &state, &policy, tab, id, action, result)
        });
    });
}

fn finish(
    app: &QuimeraWindow,
    state: &Arc<Mutex<Tabs>>,
    policy: &HostBlocklist,
    tab: TabId,
    id: NavigationId,
    action: HistoryAction,
    result: Result<
        quimera_browser_core::basic_page::StaticPage,
        quimera_browser_core::basic_page::BasicPageError,
    >,
) {
    let mut guard = state.lock().unwrap();
    let Some(target) = guard.get_mut(tab) else {
        return;
    };
    let updated = match result {
        Ok(page) => target.commit_static(id, action, page),
        Err(error) => target.fail(id, error.to_string()),
    };
    if updated && guard.active_id() == tab {
        show_active(app, &guard);
        app.set_privacy_status(
            format!(
                "Solo documentos · {} dominios · {} bloqueos acumulados",
                policy.rule_count(),
                policy.blocked_count()
            )
            .into(),
        );
    }
}
