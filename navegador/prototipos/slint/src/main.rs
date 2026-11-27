#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

slint::slint! {
    import { Button, LineEdit, VerticalBox, HorizontalBox, Palette } from "std-widgets.slint";

    export component AppWindow inherits Window {
        title: "Quimera — prototipo Slint";
        preferred-width: 1440px;
        preferred-height: 900px;
        min-width: 1100px;
        min-height: 700px;
        background: #f5f5f1;
        in property <[int]> nodes;
        private property <bool> menu-open: false;
        init => { Palette.color-scheme = ColorScheme.light; }

        HorizontalBox {
            spacing: 0px;
            Rectangle {
                width: 220px;
                background: #303733;
                VerticalBox {
                    padding: 20px;
                    spacing: 14px;
                    alignment: start;
                    Text { text: "QUIMERA"; color: #f5f5f1; font-size: 24px; }
                    Text { text: "Proyectos"; color: #e6e9e5; }
                    Text { text: "Chats"; color: #e6e9e5; }
                    Text { text: "Lienzo"; color: #8fa89a; }
                }
            }
            VerticalBox {
                padding: 20px;
                spacing: 12px;
                HorizontalBox {
                    spacing: 12px;
                    Text { text: "Lienzo nativo"; color: #303733; font-size: 22px; }
                    Button { text: "Menú fondo"; clicked => { root.menu-open = !root.menu-open; } }
                }
                LineEdit { text: "Escribe aquí para probar teclado e IME"; }
                if root.menu-open: Rectangle {
                    height: 58px;
                    background: #e6e9e5;
                    Text { text: "Abrir navegador (todavía no disponible)"; color: #303733; }
                }
                Rectangle {
                    background: #e6e9e5;
                    for node in root.nodes: Rectangle {
                        x: 20px + Math.mod(node, 10) * 88px;
                        y: 20px + Math.floor(node / 10) * 55px;
                        width: 75px;
                        height: 40px;
                        background: #8fa89a;
                        border-radius: 5px;
                    }
                }
            }
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let app = AppWindow::new()?;
    let nodes: Vec<i32> = (0..100).collect();
    app.set_nodes(slint::ModelRc::new(slint::VecModel::from(nodes)));
    app.run()
}
