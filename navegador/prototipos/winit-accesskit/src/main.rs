#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{num::NonZeroU32, rc::Rc};

use accesskit::{Action, Node, NodeId, Rect, Role, TreeId, TreeInfo, TreeUpdate};
use accesskit_winit::{Adapter, Event as AccessEvent, WindowEvent as AccessWindowEvent};
use font8x8::{BASIC_FONTS, UnicodeFonts};
use softbuffer::{Context, Surface};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, Ime, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

const ROOT: NodeId = NodeId(0);
const MENU: NodeId = NodeId(1);
const INPUT: NodeId = NodeId(2);
const CANVAS: NodeId = NodeId(3);

fn accessibility_tree(
    value: &str,
    menu_open: bool,
    focus_input: bool,
    width: f64,
    height: f64,
) -> TreeUpdate {
    let mut root = Node::new(Role::Window);
    root.set_label("Quimera, prototipo winit");
    root.set_children([MENU, INPUT, CANVAS]);
    root.set_bounds(Rect::new(0.0, 0.0, width, height));

    let mut menu = Node::new(Role::Button);
    menu.set_label(if menu_open {
        "Cerrar menú fondo"
    } else {
        "Abrir menú fondo"
    });
    menu.add_action(Action::Click);
    menu.set_bounds(Rect::new(930.0, 15.0, 1090.0, 51.0));

    let mut input = Node::new(Role::TextInput);
    input.set_label("Campo de prueba de teclado e IME");
    input.set_value(value);
    input.add_action(Action::Focus);
    input.set_bounds(Rect::new(240.0, 70.0, width - 20.0, 108.0));

    let mut canvas = Node::new(Role::Canvas);
    canvas.set_label("Lienzo con 100 nodos de prueba");
    canvas.set_bounds(Rect::new(240.0, 125.0, width - 20.0, height - 20.0));

    TreeUpdate {
        nodes: vec![(ROOT, root), (MENU, menu), (INPUT, input), (CANVAS, canvas)],
        tree: Some(TreeInfo::new(ROOT)),
        tree_id: TreeId::ROOT,
        focus: if focus_input { INPUT } else { MENU },
    }
}

#[allow(clippy::too_many_arguments)] // Prototipo descartable: coordenadas y buffer explícitos.
fn rect(
    pixels: &mut [u32],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    color: u32,
) {
    for row in y..y.saturating_add(h).min(height) {
        let start = row * width + x.min(width);
        let end = row * width + x.saturating_add(w).min(width);
        pixels[start..end].fill(color);
    }
}

fn label(
    pixels: &mut [u32],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    text: &str,
    color: u32,
) {
    for (index, ch) in text.chars().enumerate() {
        let Some(glyph) = BASIC_FONTS.get(ch) else {
            continue;
        };
        for (dy, row) in glyph.iter().enumerate() {
            for dx in 0..8 {
                if row & (1 << dx) != 0 {
                    rect(
                        pixels,
                        width,
                        height,
                        x + index * 8 + dx,
                        y + dy,
                        1,
                        1,
                        color,
                    );
                }
            }
        }
    }
}

struct App {
    context: Context<OwnedDisplayHandle>,
    proxy: winit::event_loop::EventLoopProxy<AccessEvent>,
    window: Option<Rc<Window>>,
    surface: Option<Surface<OwnedDisplayHandle, Rc<Window>>>,
    adapter: Option<Adapter>,
    input: String,
    focus_input: bool,
    menu_open: bool,
    cursor: (f64, f64),
}

impl App {
    fn update_accessibility(&mut self) {
        if let Some(adapter) = &mut self.adapter {
            let value = self.input.clone();
            let menu_open = self.menu_open;
            let focus_input = self.focus_input;
            let size = self.window.as_ref().map(|w| w.inner_size());
            let (width, height) = size
                .map(|s| (f64::from(s.width), f64::from(s.height)))
                .unwrap_or((1440.0, 900.0));
            adapter.update_if_active(|| {
                accessibility_tree(&value, menu_open, focus_input, width, height)
            });
        }
    }

    fn redraw(&mut self) {
        let (Some(window), Some(surface)) = (&self.window, &mut self.surface) else {
            return;
        };
        let size = window.inner_size();
        let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return;
        };
        surface
            .resize(width, height)
            .expect("superficie redimensionable");
        let mut buffer = surface.buffer_mut().expect("buffer disponible");
        let (w, h) = (width.get() as usize, height.get() as usize);
        buffer.fill(0x00f5f5f1);
        rect(&mut buffer, w, h, 0, 0, 220, h, 0x00303733);
        label(&mut buffer, w, h, 20, 25, "QUIMERA", 0x00f5f5f1);
        label(&mut buffer, w, h, 20, 80, "Proyectos", 0x00e6e9e5);
        label(&mut buffer, w, h, 20, 110, "Chats", 0x00e6e9e5);
        label(&mut buffer, w, h, 20, 140, "Lienzo", 0x008fa89a);
        label(&mut buffer, w, h, 240, 25, "Lienzo nativo", 0x00303733);
        rect(
            &mut buffer,
            w,
            h,
            930,
            15,
            160,
            36,
            if self.focus_input {
                0x008fa89a
            } else {
                0x001e6b43
            },
        );
        label(&mut buffer, w, h, 945, 29, "Menu fondo", 0x00ffffff);
        rect(
            &mut buffer,
            w,
            h,
            240,
            70,
            w.saturating_sub(260),
            38,
            0x00ffffff,
        );
        label(&mut buffer, w, h, 250, 84, &self.input, 0x00303733);
        rect(
            &mut buffer,
            w,
            h,
            240,
            125,
            w.saturating_sub(260),
            h.saturating_sub(145),
            0x00e6e9e5,
        );
        for node in 0..100 {
            let x = 260 + (node % 10) * 88;
            let y = 145 + (node / 10) * 55;
            rect(&mut buffer, w, h, x, y, 75, 40, 0x008fa89a);
        }
        if self.menu_open {
            rect(&mut buffer, w, h, 740, 55, 370, 46, 0x00303733);
            label(
                &mut buffer,
                w,
                h,
                752,
                74,
                "Abrir navegador (no disponible)",
                0x00ffffff,
            );
        }
        buffer.present().expect("frame presentado");
    }
}

impl ApplicationHandler<AccessEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("Quimera — prototipo winit + AccessKit")
            .with_inner_size(LogicalSize::new(1440.0, 900.0))
            .with_min_inner_size(LogicalSize::new(1100.0, 700.0))
            .with_visible(false);
        let window = Rc::new(
            event_loop
                .create_window(attributes)
                .expect("ventana nativa"),
        );
        let adapter = Adapter::with_event_loop_proxy(event_loop, &window, self.proxy.clone());
        let surface = Surface::new(&self.context, window.clone()).expect("superficie nativa");
        window.set_ime_allowed(true);
        window.set_visible(true);
        window.request_redraw();
        self.window = Some(window);
        self.surface = Some(surface);
        self.adapter = Some(adapter);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(window) = &self.window else { return };
        if id != window.id() {
            return;
        }
        if let Some(adapter) = &mut self.adapter {
            adapter.process_event(window, &event);
        }
        let mut changed = false;
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => self.redraw(),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => changed = true,
            WindowEvent::CursorMoved { position, .. } => self.cursor = (position.x, position.y),
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button,
                ..
            } => {
                if button == MouseButton::Right && self.cursor.0 >= 240.0 {
                    self.menu_open = !self.menu_open;
                    changed = true;
                } else if button == MouseButton::Left {
                    if self.cursor.1 < 55.0 && self.cursor.0 >= 930.0 {
                        self.menu_open = !self.menu_open;
                        self.focus_input = false;
                    } else if self.cursor.1 >= 70.0 && self.cursor.1 < 108.0 {
                        self.focus_input = true;
                    }
                    changed = true;
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                match event.logical_key {
                    Key::Named(NamedKey::Tab) => {
                        self.focus_input = !self.focus_input;
                        changed = true;
                    }
                    Key::Named(NamedKey::Enter) if !self.focus_input => {
                        self.menu_open = !self.menu_open;
                        changed = true;
                    }
                    Key::Named(NamedKey::Escape) => {
                        self.menu_open = false;
                        changed = true;
                    }
                    Key::Named(NamedKey::Backspace) if self.focus_input => {
                        self.input.pop();
                        changed = true;
                    }
                    Key::Character(value) if self.focus_input => {
                        self.input.push_str(&value);
                        changed = true;
                    }
                    _ => {}
                }
            }
            WindowEvent::Ime(Ime::Commit(value)) if self.focus_input => {
                self.input.push_str(&value);
                changed = true;
            }
            _ => {}
        }
        if changed {
            self.update_accessibility();
            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: AccessEvent) {
        match event.window_event {
            AccessWindowEvent::InitialTreeRequested => self.update_accessibility(),
            AccessWindowEvent::ActionRequested(request)
                if request.target_node == MENU && request.action == Action::Click =>
            {
                self.menu_open = !self.menu_open;
                self.update_accessibility();
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            AccessWindowEvent::ActionRequested(request)
                if request.target_node == INPUT && request.action == Action::Focus =>
            {
                self.focus_input = true;
                self.update_accessibility();
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::<AccessEvent>::with_user_event().build()?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let context = Context::new(event_loop.owned_display_handle())?;
    let mut app = App {
        context,
        proxy: event_loop.create_proxy(),
        window: None,
        surface: None,
        adapter: None,
        input: "Escribe aqui para probar teclado e IME".into(),
        focus_input: false,
        menu_open: false,
        cursor: (0.0, 0.0),
    };
    event_loop.run_app(&mut app)?;
    Ok(())
}
