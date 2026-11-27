#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(feature = "navegador")]
mod basic_browser;

slint::slint! {
    import { Button, LineEdit, ScrollView, HorizontalBox, VerticalBox, Palette } from "std-widgets.slint";
    export struct TabItem { id: int, label: string }
    export struct PaintItem { x: int, y: int, width: int, height: int, text: string, is-text: bool, color: color, font-size: int }

    export component QuimeraWindow inherits Window {
        title: "Quimera Lodge — experimental";
        preferred-width: 1440px;
        preferred-height: 900px;
        min-width: 1100px;
        min-height: 700px;
        in-out property <bool> dark-mode: false;
        in property <bool> browser-available: false;
        in-out property <bool> browser-open: false;
        in-out property <string> address: "https://example.org/";
        in-out property <string> page-title: "";
        in-out property <string> page-text: "";
        in property <[PaintItem]> paint-items;
        in property <int> document-height: 0;
        in-out property <string> page-status: "Vista básica experimental";
        in-out property <bool> is-loading: false;
        in-out property <string> privacy-status: "Protección no compilada";
        in property <[TabItem]> tabs;
        in property <int> active-tab-id: 0;
        private property <bool> menu-open: false;
        callback navigate(string);
        callback cancel-load();
        callback go-back();
        callback go-forward();
        callback reload-page();
        callback new-tab();
        callback close-tab();
        callback select-tab(int);
        callback open-servo(string);
        background: dark-mode ? #202824 : #f5f5f1;
        init => { Palette.color-scheme = ColorScheme.light; }

        HorizontalBox {
            spacing: 0px;
            Rectangle {
                width: 220px;
                background: dark-mode ? #151d19 : #303733;
                VerticalBox {
                    padding: 20px;
                    spacing: 18px;
                    alignment: start;
                    Text { text: "QUIMERA"; color: #f5f5f1; font-size: 24px; font-weight: 700; }
                    Text { text: "Host nativo"; color: #8fa89a; font-size: 13px; }
                    Text { text: "Lienzo"; color: #f5f5f1; }
                    if root.browser-open: Text { text: "Lodge · experimental"; color: #8fa89a; }
                }
            }
            VerticalBox {
                padding: 20px;
                spacing: 16px;
                HorizontalBox {
                    height: 48px;
                    spacing: 16px;
                    Text {
                        text: root.browser-open ? "Lodge · vista básica" : "Lienzo";
                        color: dark-mode ? #f5f5f1 : #303733;
                        font-size: 22px;
                    }
                    Button {
                        width: 130px;
                        text: root.dark-mode ? "Tema claro" : "Tema oscuro";
                        clicked => {
                            root.dark-mode = !root.dark-mode;
                            Palette.color-scheme = root.dark-mode ? ColorScheme.dark : ColorScheme.light;
                        }
                    }
                }
                LineEdit {
                    height: 40px;
                    placeholder-text: "Buscar (entrada nativa de prueba)";
                }
                if !root.browser-open: Rectangle {
                    background: dark-mode ? #29332d : #e6e9e5;
                    TouchArea {
                        width: 100%;
                        height: 100%;
                        pointer-event(event) => {
                            if event.button == PointerEventButton.right && event.kind == PointerEventKind.down {
                                root.menu-open = true;
                            }
                        }
                    }
                    Text {
                        text: "Lienzo aún sin datos: migración de Quimera en curso\nClic derecho para abrir el menú";
                        color: dark-mode ? #e6e9e5 : #5e6e65;
                        horizontal-alignment: center;
                        vertical-alignment: center;
                    }
                    if root.menu-open: VerticalBox {
                        x: 20px;
                        y: 20px;
                        width: 240px;
                        height: 54px;
                        if root.browser-available: Button {
                            text: "Abrir Lodge (experimental)";
                            clicked => { root.browser-open = true; root.menu-open = false; }
                        }
                    }
                }
                if root.browser-open: VerticalBox {
                    spacing: 8px;
                    HorizontalBox {
                        height: 40px;
                        spacing: 6px;
                        for tab in root.tabs: Button {
                            width: 130px;
                            text: tab.id == root.active-tab-id ? "● " + tab.label : tab.label;
                            clicked => { root.select-tab(tab.id); }
                        }
                        Button { width: 68px; text: "+"; clicked => { root.new-tab(); } }
                        Button { width: 76px; text: "Cerrar"; clicked => { root.close-tab(); } }
                    }
                    HorizontalBox {
                        height: 40px;
                        spacing: 8px;
                        Button { width: 50px; text: "←"; clicked => { root.go-back(); } }
                        Button { width: 50px; text: "→"; clicked => { root.go-forward(); } }
                        Button { width: 72px; text: "Recargar"; clicked => { root.reload-page(); } }
                        Button { width: 72px; text: "Parar"; enabled: root.is-loading; clicked => { root.cancel-load(); } }
                        Button { width: 100px; text: "Lienzo"; clicked => { root.browser-open = false; root.cancel-load(); } }
                        Button { width: 112px; text: "Probar Servo"; clicked => { root.open-servo(root.address); } }
                    }
                    HorizontalBox {
                        height: 40px;
                        spacing: 8px;
                        LineEdit {
                            text <=> root.address;
                            accepted(value) => { root.navigate(value); }
                        }
                        Button { width: 60px; text: "Ir"; clicked => { root.navigate(root.address); } }
                    }
                    Text { text: root.privacy-status; color: dark-mode ? #8fa89a : #5e6e65; font-size: 12px; }
                    Text { text: root.page-status; color: dark-mode ? #8fa89a : #5e6e65; font-size: 12px; }
                    Text { text: root.page-title; color: dark-mode ? #f5f5f1 : #303733; font-size: 20px; }
                    ScrollView {
                        viewport-width: self.width;
                        viewport-height: root.document-height * 1px;
                        Rectangle {
                            width: parent.width;
                            height: root.document-height * 1px;
                            background: #ffffff;
                            for item in root.paint-items: Rectangle {
                                x: item.x * 1px;
                                y: item.y * 1px;
                                width: item.width * 1px;
                                height: item.height * 1px;
                                background: item.is-text ? #00000000 : item.color;
                                if item.is-text: Text {
                                    text: item.text;
                                    color: item.color;
                                    font-size: item.font-size * 1px;
                                    wrap: no-wrap;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let app = QuimeraWindow::new()?;
    #[cfg(feature = "navegador")]
    {
        app.set_browser_available(true);
        basic_browser::bind(&app);
    }
    app.run()
}
