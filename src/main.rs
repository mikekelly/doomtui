mod doom_bridge;
mod framebuffer;
mod input;

use std::sync::Arc;
use std::time::Duration;

use ftui::{App, Cell, Cmd, Event, Frame, KeyCode, KeyEvent, KeyEventKind, Model, Modifiers, PackedRgba, ScreenMode};
use ftui_runtime::{Every, Subscription};

use doom_bridge::{DoomState, DOOM_HEIGHT, DOOM_WIDTH};

enum Msg {
    Tick,
    KeyPress(KeyEvent),
    KeyRelease(KeyEvent),
    Quit,
    Noop,
}

impl From<Event> for Msg {
    fn from(e: Event) -> Self {
        match e {
            Event::Key(k) if k.modifiers.contains(Modifiers::CTRL) && k.code == KeyCode::Char('c') => {
                Msg::Quit
            }
            Event::Key(k) if k.kind == KeyEventKind::Release => Msg::KeyRelease(k),
            Event::Key(k) if k.kind == KeyEventKind::Press || k.kind == KeyEventKind::Repeat => {
                Msg::KeyPress(k)
            }
            Event::Tick => Msg::Tick,
            _ => Msg::Noop,
        }
    }
}

struct DoomModel {
    state: Arc<DoomState>,
    fb_snapshot: Vec<u32>,
    prev_shift: bool,
    prev_ctrl: bool,
    prev_alt: bool,
}

impl DoomModel {
    fn new(state: Arc<DoomState>) -> Self {
        Self {
            state,
            fb_snapshot: vec![0u32; DOOM_WIDTH * DOOM_HEIGHT],
            prev_shift: false,
            prev_ctrl: false,
            prev_alt: false,
        }
    }

    fn handle_key(&mut self, key: &KeyEvent, pressed: bool) {
        let mut queue = self.state.key_queue.lock().unwrap();

        // Handle modifier state changes
        let shift = key.modifiers.contains(Modifiers::SHIFT);
        let ctrl = key.modifiers.contains(Modifiers::CTRL);
        let alt = key.modifiers.contains(Modifiers::ALT);

        for (doom_key, is_pressed) in input::modifier_keys(shift, ctrl, alt) {
            let was_pressed = match doom_key {
                0xb6 => self.prev_shift, // KEY_RSHIFT
                0x9d => self.prev_ctrl,  // KEY_RCTRL
                0xb8 => self.prev_alt,   // KEY_RALT
                _ => false,
            };
            if is_pressed != was_pressed {
                queue.push_back((is_pressed, doom_key));
            }
        }
        self.prev_shift = shift;
        self.prev_ctrl = ctrl;
        self.prev_alt = alt;

        // Handle the actual key
        if let Some(doom_key) = input::map_key(&key.code) {
            queue.push_back((pressed, doom_key));
        }
    }
}

impl Model for DoomModel {
    type Message = Msg;

    fn init(&mut self) -> Cmd<Self::Message> {
        Cmd::none()
    }

    fn update(&mut self, msg: Msg) -> Cmd<Self::Message> {
        match msg {
            Msg::Tick => {
                let fb = self.state.framebuffer.lock().unwrap();
                self.fb_snapshot.copy_from_slice(&fb);
            }
            Msg::KeyPress(k) => self.handle_key(&k, true),
            Msg::KeyRelease(k) => self.handle_key(&k, false),
            Msg::Quit => return Cmd::quit(),
            Msg::Noop => {}
        }
        Cmd::none()
    }

    fn view(&self, frame: &mut Frame) {
        // Fill background black first
        let bg = Cell::from_char(' ').with_bg(PackedRgba::BLACK);
        for y in 0..frame.buffer.height() {
            for x in 0..frame.buffer.width() {
                frame.buffer.set_raw(x, y, bg);
            }
        }
        framebuffer::render_framebuffer(&self.fb_snapshot, &mut frame.buffer);
    }

    fn subscriptions(&self) -> Vec<Box<dyn Subscription<Self::Message>>> {
        vec![Box::new(Every::new(Duration::from_millis(33), || Msg::Tick))]
    }
}

fn main() -> std::io::Result<()> {
    let state = Arc::new(DoomState::new());
    doom_bridge::init_state(state.clone());

    doom_bridge::spawn_doom_thread(state.clone());

    let model = DoomModel::new(state);
    App::new(model)
        .screen_mode(ScreenMode::AltScreen)
        .run()
}
