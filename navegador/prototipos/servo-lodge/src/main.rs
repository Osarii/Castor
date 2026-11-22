use std::{error::Error, rc::Rc};

use euclid::Scale;
use servo::{
    InputEvent, Key, KeyState, KeyboardEvent, Location, Modifiers, MouseButton, MouseButtonAction,
    MouseButtonEvent, MouseMoveEvent, NamedKey, RenderingContext, Servo, ServoBuilder, WebView,
    WebViewBuilder, WheelDelta, WheelEvent, WheelMode, WindowRenderingContext,
};
use tracing::warn;
use url::Url;
use webrender_api::units::DevicePoint;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    keyboard::{KeyCode, PhysicalKey},
    raw_window_handle::{HasDisplayHandle, HasWindowHandle},
    window::{Window, WindowId},
};

fn main() -> Result<(), Box<dyn Error>> {
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .expect("install rustls crypto provider");

    let url = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "https://example.org/".to_owned());
    let initial_url = Url::parse(&url)?;
    let event_loop = EventLoop::<UserEvent>::with_user_event().build()?;
    let proxy = event_loop.create_proxy();
    event_loop.run_app(&mut App::new(proxy, initial_url))?;
    Ok(())
}

#[derive(Debug)]
enum UserEvent {
    ServoWake,
    FrameReady,
}

struct FrameDelegate(EventLoopProxy<UserEvent>);

impl servo::WebViewDelegate for FrameDelegate {
    fn notify_new_frame_ready(&self, _: WebView) {
        let _ = self.0.send_event(UserEvent::FrameReady);
    }
}

struct AppState {
    window: Window,
    servo: Servo,
    rendering_context: Rc<WindowRenderingContext>,
    webview: WebView,
    cursor: DevicePoint,
    modifiers: Modifiers,
}

struct App {
    proxy: EventLoopProxy<UserEvent>,
    initial_url: Url,
    state: Option<AppState>,
}

impl App {
    fn new(proxy: EventLoopProxy<UserEvent>, initial_url: Url) -> Self {
        Self {
            proxy,
            initial_url,
            state: None,
        }
    }

    fn spin(&self) {
        if let Some(state) = &self.state {
            state.servo.spin_event_loop();
        }
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_some() {
            return;
        }

        let window = event_loop
            .create_window(Window::default_attributes().with_title("Lodge · Servo experimental"))
            .expect("create Servo window");
        let display_handle = event_loop.display_handle().expect("display handle");
        let window_handle = window.window_handle().expect("window handle");
        let rendering_context = Rc::new(
            WindowRenderingContext::new(display_handle, window_handle, window.inner_size())
                .expect("create Servo rendering context"),
        );
        let _ = rendering_context.make_current();

        let servo = ServoBuilder::default()
            .event_loop_waker(Box::new(Waker(self.proxy.clone())))
            .build();
        servo.setup_logging();

        let webview = WebViewBuilder::new(&servo, rendering_context.clone())
            .url(self.initial_url.clone())
            .hidpi_scale_factor(Scale::new(window.scale_factor() as f32))
            .delegate(Rc::new(FrameDelegate(self.proxy.clone())))
            .build();

        self.state = Some(AppState {
            window,
            servo,
            rendering_context,
            webview,
            cursor: DevicePoint::zero(),
            modifiers: Modifiers::empty(),
        });
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::ServoWake => self.spin(),
            UserEvent::FrameReady => {
                if let Some(state) = &self.state {
                    state.window.request_redraw();
                }
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        self.spin();
        let Some(state) = &mut self.state else { return };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                state.webview.paint();
                state.rendering_context.present();
            }
            WindowEvent::Resized(size) => state.webview.resize(size),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                state
                    .webview
                    .set_hidpi_scale_factor(Scale::new(scale_factor as f32));
            }
            WindowEvent::CursorMoved { position, .. } => {
                state.cursor = DevicePoint::new(position.x as f32, position.y as f32);
                state
                    .webview
                    .notify_input_event(InputEvent::MouseMove(MouseMoveEvent::new(
                        state.cursor.into(),
                    )));
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                let key_modifiers = modifiers.state();
                state.modifiers = Modifiers::empty();
                if key_modifiers.shift_key() {
                    state.modifiers |= Modifiers::SHIFT;
                }
                if key_modifiers.control_key() {
                    state.modifiers |= Modifiers::CONTROL;
                }
                if key_modifiers.alt_key() {
                    state.modifiers |= Modifiers::ALT;
                }
                if key_modifiers.super_key() {
                    state.modifiers |= Modifiers::META;
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (x, y, mode) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => {
                        ((x * 76.0) as f64, (y * 76.0) as f64, WheelMode::DeltaLine)
                    }
                    MouseScrollDelta::PixelDelta(delta) => {
                        (delta.x, delta.y, WheelMode::DeltaPixel)
                    }
                };
                state
                    .webview
                    .notify_input_event(InputEvent::Wheel(WheelEvent::new(
                        WheelDelta { x, y, z: 0.0, mode },
                        state.cursor.into(),
                    )));
            }
            WindowEvent::MouseInput {
                state: button_state,
                button,
                ..
            } => {
                let button = match button {
                    winit::event::MouseButton::Left => MouseButton::Primary,
                    winit::event::MouseButton::Right => MouseButton::Secondary,
                    winit::event::MouseButton::Middle => MouseButton::Auxiliary,
                    winit::event::MouseButton::Back => MouseButton::Back,
                    winit::event::MouseButton::Forward => MouseButton::Forward,
                    winit::event::MouseButton::Other(value) => MouseButton::Other(value),
                };
                let action = if button_state == ElementState::Pressed {
                    MouseButtonAction::Down
                } else {
                    MouseButtonAction::Up
                };
                state
                    .webview
                    .notify_input_event(InputEvent::MouseButton(MouseButtonEvent::new(
                        action,
                        button,
                        state.cursor.into(),
                    )));
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed
                    && !event.repeat
                    && event.physical_key == PhysicalKey::Code(KeyCode::F5) =>
            {
                state.webview.reload();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let key = match &event.logical_key {
                    winit::keyboard::Key::Character(text) => Key::Character(
                        event
                            .text
                            .as_ref()
                            .map_or_else(|| text.to_string(), ToString::to_string),
                    ),
                    winit::keyboard::Key::Named(named) => format!("{named:?}")
                        .parse::<NamedKey>()
                        .map_or(NamedKey::Unidentified, |key| key)
                        .into(),
                    winit::keyboard::Key::Unidentified(_) => NamedKey::Unidentified.into(),
                    winit::keyboard::Key::Dead(_) => Key::Named(NamedKey::Dead),
                };
                let code = match event.physical_key {
                    PhysicalKey::Code(code) => format!("{code:?}")
                        .parse::<servo::Code>()
                        .unwrap_or(servo::Code::Unidentified),
                    PhysicalKey::Unidentified(_) => servo::Code::Unidentified,
                };
                let key_state = if event.state == ElementState::Pressed {
                    KeyState::Down
                } else {
                    KeyState::Up
                };
                state.webview.notify_input_event(InputEvent::Keyboard(
                    KeyboardEvent::new_without_event(
                        key_state,
                        key,
                        code,
                        Location::Standard,
                        state.modifiers,
                        event.repeat,
                        false,
                    ),
                ));
            }
            _ => {}
        }
    }
}

#[derive(Clone)]
struct Waker(EventLoopProxy<UserEvent>);

impl servo::EventLoopWaker for Waker {
    fn clone_box(&self) -> Box<dyn servo::EventLoopWaker> {
        Box::new(self.clone())
    }

    fn wake(&self) {
        if let Err(error) = self.0.send_event(UserEvent::ServoWake) {
            warn!(?error, "Servo event loop wake failed");
        }
    }
}
