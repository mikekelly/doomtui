use std::collections::VecDeque;
use std::ffi::CString;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

pub const DOOM_WIDTH: usize = 640;
pub const DOOM_HEIGHT: usize = 400;

pub struct DoomState {
    pub framebuffer: Mutex<Vec<u32>>,
    pub key_queue: Mutex<VecDeque<(bool, u8)>>,
    pub start_time: Instant,
}

impl DoomState {
    pub fn new() -> Self {
        Self {
            framebuffer: Mutex::new(vec![0u32; DOOM_WIDTH * DOOM_HEIGHT]),
            key_queue: Mutex::new(VecDeque::new()),
            start_time: Instant::now(),
        }
    }
}

static DOOM_STATE: OnceLock<Arc<DoomState>> = OnceLock::new();

pub fn init_state(state: Arc<DoomState>) {
    let _ = DOOM_STATE.set(state);
}

fn state() -> &'static Arc<DoomState> {
    DOOM_STATE.get().expect("DoomState not initialized")
}

unsafe extern "C" {
    pub static mut DG_ScreenBuffer: *mut u32;
    pub fn doomgeneric_Create(argc: i32, argv: *mut *mut i8);
    pub fn doomgeneric_Tick();
}

#[unsafe(no_mangle)]
pub extern "C" fn DG_Init() {}

#[unsafe(no_mangle)]
pub extern "C" fn DG_DrawFrame() {
    let s = state();
    unsafe {
        let src = std::slice::from_raw_parts(DG_ScreenBuffer, DOOM_WIDTH * DOOM_HEIGHT);
        let mut fb = s.framebuffer.lock().unwrap();
        fb.copy_from_slice(src);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn DG_SleepMs(ms: u32) {
    std::thread::sleep(std::time::Duration::from_millis(ms as u64));
}

#[unsafe(no_mangle)]
pub extern "C" fn DG_GetTicksMs() -> u32 {
    state().start_time.elapsed().as_millis() as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn DG_GetKey(pressed: *mut i32, doom_key: *mut u8) -> i32 {
    let s = state();
    let mut queue = s.key_queue.lock().unwrap();
    if let Some((is_pressed, key)) = queue.pop_front() {
        unsafe {
            *pressed = if is_pressed { 1 } else { 0 };
            *doom_key = key;
        }
        1
    } else {
        0
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn DG_SetWindowTitle(_title: *const i8) {}

pub fn spawn_doom_thread(state: Arc<DoomState>) {
    let _ = state; // state already in OnceLock
    std::thread::spawn(|| {
        let wad_path = CString::new("tmp/terminal-doom/doom1.wad").unwrap();
        let iwad_flag = CString::new("-iwad").unwrap();
        let prog_name = CString::new("doomtui").unwrap();

        let mut argv_ptrs: Vec<*mut i8> = vec![
            prog_name.as_ptr() as *mut i8,
            iwad_flag.as_ptr() as *mut i8,
            wad_path.as_ptr() as *mut i8,
        ];

        unsafe {
            doomgeneric_Create(argv_ptrs.len() as i32, argv_ptrs.as_mut_ptr());
            loop {
                doomgeneric_Tick();
            }
        }
    });
}
