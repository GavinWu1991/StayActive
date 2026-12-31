//! Stay-active loop: enigo mouse move and keepawake assertion.

#[cfg(debug_assertions)]
macro_rules! dev_log {
    ($($t:tt)*) => {{
        let _msg = format!("[StayActive:auto] {}", format!($($t)*));
        eprintln!("{}", _msg);
        crate::dev_log_write(&_msg);
    }}
}
#[cfg(not(debug_assertions))]
macro_rules! dev_log {
    ($($t:tt)*) => {}
}

use enigo::Mouse;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

static RUNNING: AtomicBool = AtomicBool::new(false);
static CANCELLED: AtomicBool = AtomicBool::new(false);
static PAUSED_FOR_USER_ACTIVITY: AtomicBool = AtomicBool::new(false);
static PAUSED_FOR_FULLSCREEN: AtomicBool = AtomicBool::new(false);
static RNG_COUNTER: AtomicU64 = AtomicU64::new(1);

pub struct AutomationConfig {
    pub interval_min_sec: u64,
    pub interval_max_sec: u64,
    pub random_interval: bool,
    pub move_pixels_min: u32,
    pub move_pixels_max: u32,
    pub simulate_move: bool,
    pub zen_jiggle: bool,
    pub simulate_click: bool,
    pub click_button: String,
    pub prevent_sleep: bool,
    pub pause_on_user_activity: bool,
    pub idle_resume_sec: u64,
    pub humanized_mode: bool,
    pub avoid_fullscreen: bool,
}

pub fn set_running(r: bool) {
    dev_log!("set_running({})", r);
    RUNNING.store(r, Ordering::SeqCst);
}

pub fn is_running() -> bool {
    RUNNING.load(Ordering::SeqCst)
}

pub fn set_paused_for_user_activity(paused: bool) {
    dev_log!("set_paused_for_user_activity({})", paused);
    PAUSED_FOR_USER_ACTIVITY.store(paused, Ordering::SeqCst);
}

pub fn is_paused_for_user_activity() -> bool {
    PAUSED_FOR_USER_ACTIVITY.load(Ordering::SeqCst)
}

pub fn set_paused_for_fullscreen(paused: bool) {
    dev_log!("set_paused_for_fullscreen({})", paused);
    PAUSED_FOR_FULLSCREEN.store(paused, Ordering::SeqCst);
}

pub fn is_paused_for_fullscreen() -> bool {
    PAUSED_FOR_FULLSCREEN.load(Ordering::SeqCst)
}

pub fn cancel() {
    CANCELLED.store(true, Ordering::SeqCst);
}

pub fn clear_cancelled() {
    CANCELLED.store(false, Ordering::SeqCst);
}

/// Menu bar height (points). Avoid moving mouse into this region so we don't affect our tray icon/menu.
#[cfg(target_os = "macos")]
const MENU_BAR_AVOID_HEIGHT: i32 = 28;

const SELF_SIMULATION_GRACE_MS: u64 = 500;
const POLL_TICK_MS: u64 = 500;
const FULLSCREEN_POLL_MS: u64 = 1500;
const MAX_CLAMPED_IDLE_SECS: f64 = 86_400.0;
const HUMANIZED_MAX_REST_SECS: u64 = 900;
const HUMANIZED_STEP_DELAY_MIN_MS: u64 = 12;
const HUMANIZED_STEP_DELAY_MAX_MS: u64 = 24;
const ZEN_JIGGLE_HOLD_MS: u64 = 20;

/// Lightweight xorshift64 PRNG so consecutive draws are uncorrelated.
struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    fn from_seed(seed: u64) -> Self {
        let non_zero = if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed };
        Self { state: non_zero }
    }

    fn seeded() -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x517c_c1b7_2722_0a95);
        let counter = RNG_COUNTER.fetch_add(1, Ordering::Relaxed);
        Self::from_seed(nanos ^ counter.wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    fn range_inclusive(&mut self, min: u64, max: u64) -> u64 {
        if max <= min {
            return min;
        }
        min + (self.next_u64() % (max - min + 1))
    }

    fn bool(&mut self) -> bool {
        (self.next_u64() & 1) == 1
    }
}

/// Generates humanized burst-and-rest intervals instead of flat uniform random delays.
struct HumanizedRhythm {
    burst_remaining: u32,
}

impl HumanizedRhythm {
    fn new(rng: &mut SimpleRng) -> Self {
        Self {
            burst_remaining: rng.range_inclusive(2, 4) as u32,
        }
    }

    fn next_delay_secs(&mut self, config: &AutomationConfig, rng: &mut SimpleRng) -> u64 {
        let base = pick_base_delay_secs(config, rng);
        if self.burst_remaining > 0 {
            self.burst_remaining -= 1;
            // Mild ±20% jitter inside a burst, always at least 1s.
            let jitter_pct = rng.range_inclusive(80, 120);
            ((base as u128 * jitter_pct as u128) / 100)
                .clamp(1, HUMANIZED_MAX_REST_SECS as u128) as u64
        } else {
            // Start a fresh burst after a natural rest pause (2.0x - 3.5x base).
            self.burst_remaining = rng.range_inclusive(2, 4) as u32;
            let rest_pct = rng.range_inclusive(200, 350);
            ((base as u128 * rest_pct as u128) / 100)
                .clamp(base as u128, HUMANIZED_MAX_REST_SECS as u128) as u64
        }
    }
}

/// Computes relative integer steps along a gentle quadratic curve from (0, 0) to (total_dx, total_dy).
/// The returned deltas always sum exactly to (total_dx, total_dy).
fn compute_smooth_move_steps(
    total_dx: i32,
    total_dy: i32,
    curve_offset: i32,
    steps: usize,
) -> Vec<(i32, i32)> {
    let steps = steps.max(1);
    if steps == 1 || (total_dx == 0 && total_dy == 0) {
        return vec![(total_dx, total_dy)];
    }
    let len = ((total_dx as f64).hypot(total_dy as f64)).max(1.0);
    // Unit perpendicular vector for a subtle arc.
    let perp_x = -(total_dy as f64) / len;
    let perp_y = (total_dx as f64) / len;
    let mut prev_x = 0i32;
    let mut prev_y = 0i32;
    let mut out = Vec::with_capacity(steps);

    for i in 1..=steps {
        let (target_x, target_y) = if i == steps {
            (total_dx, total_dy)
        } else {
            let t = i as f64 / steps as f64;
            let arc = 4.0 * t * (1.0 - t) * (curve_offset as f64);
            let x = (total_dx as f64 * t + perp_x * arc).round() as i32;
            let y = (total_dy as f64 * t + perp_y * arc).round() as i32;
            (x, y)
        };
        out.push((target_x - prev_x, target_y - prev_y));
        prev_x = target_x;
        prev_y = target_y;
    }
    out
}

#[derive(Debug, Clone, Copy)]
struct RectF {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

/// Returns true when a normal-layer window essentially covers an entire display.
fn is_rect_covering_display(win: RectF, display: RectF) -> bool {
    const TOL: f64 = 2.0;
    win.w >= display.w - TOL
        && win.h >= display.h - TOL
        && (win.x - display.x).abs() <= TOL
        && (win.y - display.y).abs() <= TOL
}

/// Returns true when window metadata indicates an active macOS screen-sharing session.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn is_screen_sharing_window(owner_name: &str, window_name: &str) -> bool {
    let owner = owner_name.to_ascii_lowercase();
    let title = window_name.to_ascii_lowercase();
    owner == "screen sharing"
        || owner == "screensharingd"
        || title.contains("you are screen sharing")
        || title.contains("zoom share")
}

/// Tracks real human input vs. StayActive's own simulated mouse activity.
struct HumanActivityTracker {
    threshold_secs: f64,
    last_human_input_at: Option<Instant>,
    last_simulated_at: Option<Instant>,
    paused: bool,
}

impl HumanActivityTracker {
    fn new(now: Instant, initial_sys_idle_secs: f64, threshold_secs: u64) -> Self {
        let idle = initial_sys_idle_secs.clamp(0.0, MAX_CLAMPED_IDLE_SECS);
        let threshold = threshold_secs as f64;
        if idle >= threshold {
            Self {
                threshold_secs: threshold,
                last_human_input_at: None,
                last_simulated_at: None,
                paused: false,
            }
        } else {
            let last_human_input_at = now.checked_sub(Duration::from_secs_f64(idle));
            let paused = last_human_input_at.is_some();
            Self {
                threshold_secs: threshold,
                last_human_input_at,
                last_simulated_at: None,
                paused,
            }
        }
    }

    fn record_simulation(&mut self, now: Instant) {
        self.last_simulated_at = Some(now);
    }

    fn poll(&mut self, now: Instant, sys_idle_secs: f64) -> bool {
        let idle = sys_idle_secs.clamp(0.0, MAX_CLAMPED_IDLE_SECS);
        if let Some(ev) = now.checked_sub(Duration::from_secs_f64(idle)) {
            let is_self_simulated = self
                .last_simulated_at
                .is_some_and(|sim_at| ev <= sim_at + Duration::from_millis(SELF_SIMULATION_GRACE_MS));
            if !is_self_simulated {
                self.last_human_input_at = Some(ev);
            }
        }

        let human_idle_secs = match self.last_human_input_at {
            Some(t) => now.saturating_duration_since(t).as_secs_f64(),
            None => f64::INFINITY,
        };
        self.paused = human_idle_secs < self.threshold_secs;
        self.paused
    }
}

fn pick_base_delay_secs(config: &AutomationConfig, rng: &mut SimpleRng) -> u64 {
    if config.random_interval {
        rng.range_inclusive(config.interval_min_sec, config.interval_max_sec)
    } else {
        config.interval_min_sec
    }
}

fn pick_delay_secs(
    config: &AutomationConfig,
    rhythm: &mut HumanizedRhythm,
    rng: &mut SimpleRng,
) -> u64 {
    if config.humanized_mode {
        rhythm.next_delay_secs(config, rng)
    } else {
        pick_base_delay_secs(config, rng)
    }
}

/// Generates a bidirectional random displacement `(dx, dy)` with magnitudes in `[min, max]`.
/// Each axis randomly chooses `+` or `-` so the cursor does not drift monotonically into one corner.
fn compute_movement_delta(min_px: u32, max_px: u32, rng: &mut SimpleRng) -> (i32, i32) {
    let mag_x = rng.range_inclusive(min_px as u64, max_px as u64) as i32;
    let mag_y = rng.range_inclusive(min_px as u64, max_px as u64) as i32;
    let sx = if rng.bool() { 1 } else { -1 };
    let sy = if rng.bool() { 1 } else { -1 };
    (mag_x * sx, mag_y * sy)
}

/// Computes an in-place Zen Jiggle sequence whose total net displacement is always `(0, 0)`.
fn compute_zen_jiggle_steps(dx: i32, dy: i32) -> [(i32, i32); 2] {
    [(dx, dy), (-dx, -dy)]
}

fn perform_simulated_activity(
    enigo: &mut Option<enigo::Enigo>,
    config: &AutomationConfig,
    rng: &mut SimpleRng,
) {
    let Some(enigo) = enigo.as_mut() else {
        return;
    };

    if config.simulate_move {
        let (dx, dy) = if config.zen_jiggle {
            // Ensure at least a 1px pulse in Zen Jiggle when range includes 0.
            let min_px = config.move_pixels_min.max(1);
            let max_px = config.move_pixels_max.max(min_px);
            compute_movement_delta(min_px, max_px, rng)
        } else {
            compute_movement_delta(config.move_pixels_min, config.move_pixels_max, rng)
        };

        #[cfg(target_os = "macos")]
        let skip_move = would_move_into_menu_bar(dx, dy);
        #[cfg(not(target_os = "macos"))]
        let skip_move = false;

        if !skip_move {
            if config.humanized_mode {
                let steps = rng.range_inclusive(3, 5) as usize;
                let curve_sign = if rng.bool() { 1 } else { -1 };
                let curve_offset = if dx.abs().max(dy.abs()) >= 2 { curve_sign } else { 0 };
                for (step_dx, step_dy) in compute_smooth_move_steps(dx, dy, curve_offset, steps) {
                    if CANCELLED.load(Ordering::SeqCst) {
                        return;
                    }
                    if step_dx != 0 || step_dy != 0 {
                        let _ = enigo.move_mouse(step_dx, step_dy, enigo::Coordinate::Rel);
                    }
                    let delay_ms = rng.range_inclusive(
                        HUMANIZED_STEP_DELAY_MIN_MS,
                        HUMANIZED_STEP_DELAY_MAX_MS,
                    );
                    std::thread::sleep(Duration::from_millis(delay_ms));
                }
                if config.zen_jiggle && (dx != 0 || dy != 0) && !CANCELLED.load(Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_millis(ZEN_JIGGLE_HOLD_MS));
                    let _ = enigo.move_mouse(-dx, -dy, enigo::Coordinate::Rel);
                }
            } else if config.zen_jiggle {
                let [(out_dx, out_dy), (back_dx, back_dy)] = compute_zen_jiggle_steps(dx, dy);
                let _ = enigo.move_mouse(out_dx, out_dy, enigo::Coordinate::Rel);
                std::thread::sleep(Duration::from_millis(ZEN_JIGGLE_HOLD_MS));
                if !CANCELLED.load(Ordering::SeqCst) {
                    let _ = enigo.move_mouse(back_dx, back_dy, enigo::Coordinate::Rel);
                }
            } else {
                let _ = enigo.move_mouse(dx, dy, enigo::Coordinate::Rel);
            }
        }
    }

    if config.simulate_click {
        #[cfg(target_os = "macos")]
        if would_move_into_menu_bar(0, 0) {
            // Avoid clicking in the menu bar (could open/close tray menu).
            return;
        }

        let button = match config.click_button.as_str() {
            "right" => enigo::Button::Right,
            _ => enigo::Button::Left,
        };
        let _ = enigo.button(button, enigo::Direction::Click);
    }
}

/// Run the stay-active loop until cancelled (blocking). Call from std::thread::spawn.
pub fn run_loop_blocking<F>(config: AutomationConfig, on_pause_changed: F)
where
    F: Fn(bool),
{
    dev_log!("run_loop_blocking start");
    set_running(true);
    clear_cancelled();
    set_paused_for_user_activity(false);
    set_paused_for_fullscreen(false);

    #[cfg(target_os = "macos")]
    let _assertion = if config.prevent_sleep {
        keepawake::Builder::default()
            .display(false)
            .idle(true)
            .reason("StayActive")
            .create()
            .ok()
    } else {
        None
    };
    #[cfg(not(target_os = "macos"))]
    let _ = config.prevent_sleep;

    let mut enigo = if config.simulate_move || config.simulate_click {
        match enigo::Enigo::new(&enigo::Settings::default()) {
            Ok(e) => Some(e),
            Err(_) => {
                dev_log!("run_loop_blocking Enigo::new failed, setting running=false");
                set_paused_for_user_activity(false);
                set_paused_for_fullscreen(false);
                set_running(false);
                return;
            }
        }
    } else {
        None
    };

    let mut rng = SimpleRng::seeded();
    let mut rhythm = HumanizedRhythm::new(&mut rng);
    let mut tracker = HumanActivityTracker::new(
        Instant::now(),
        seconds_since_last_user_input(),
        config.idle_resume_sec,
    );
    let mut paused_user = false;
    let mut paused_fullscreen = false;
    let mut next_fullscreen_poll = Instant::now();

    if config.pause_on_user_activity && tracker.paused {
        paused_user = true;
        set_paused_for_user_activity(true);
    }
    if config.avoid_fullscreen && is_fullscreen_or_screen_sharing() {
        paused_fullscreen = true;
        set_paused_for_fullscreen(true);
        next_fullscreen_poll = Instant::now() + Duration::from_millis(FULLSCREEN_POLL_MS);
    }
    let mut was_paused = paused_user || paused_fullscreen;
    if was_paused {
        on_pause_changed(true);
    }

    let mut next_action_at = Instant::now() + Duration::from_secs(pick_delay_secs(&config, &mut rhythm, &mut rng));

    while !CANCELLED.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(POLL_TICK_MS));
        if CANCELLED.load(Ordering::SeqCst) {
            break;
        }

        let now = Instant::now();
        if config.pause_on_user_activity {
            let next_user = tracker.poll(now, seconds_since_last_user_input());
            if next_user != paused_user {
                paused_user = next_user;
                set_paused_for_user_activity(paused_user);
            }
        }
        if config.avoid_fullscreen && now >= next_fullscreen_poll {
            let next_fs = is_fullscreen_or_screen_sharing();
            next_fullscreen_poll = now + Duration::from_millis(FULLSCREEN_POLL_MS);
            if next_fs != paused_fullscreen {
                paused_fullscreen = next_fs;
                set_paused_for_fullscreen(paused_fullscreen);
            }
        }

        let paused_now = paused_user || paused_fullscreen;
        if paused_now != was_paused {
            was_paused = paused_now;
            on_pause_changed(paused_now);
            if !paused_now {
                // Just resumed from idle or fullscreen; run one tick immediately.
                next_action_at = now;
            }
        }
        if paused_now {
            continue;
        }

        if now >= next_action_at {
            if config.pause_on_user_activity {
                let next_user = tracker.poll(Instant::now(), seconds_since_last_user_input());
                if next_user {
                    paused_user = true;
                    set_paused_for_user_activity(true);
                    if !was_paused {
                        was_paused = true;
                        on_pause_changed(true);
                    }
                    continue;
                }
            }
            if config.avoid_fullscreen && is_fullscreen_or_screen_sharing() {
                paused_fullscreen = true;
                set_paused_for_fullscreen(true);
                next_fullscreen_poll = Instant::now() + Duration::from_millis(FULLSCREEN_POLL_MS);
                if !was_paused {
                    was_paused = true;
                    on_pause_changed(true);
                }
                continue;
            }

            perform_simulated_activity(&mut enigo, &config, &mut rng);
            if config.simulate_move || config.simulate_click {
                tracker.record_simulation(Instant::now());
            }
            next_action_at = Instant::now() + Duration::from_secs(pick_delay_secs(&config, &mut rhythm, &mut rng));
        }
    }

    dev_log!("run_loop_blocking exit (cancelled)");
    set_paused_for_user_activity(false);
    set_paused_for_fullscreen(false);
    set_running(false);
}

/// On macOS, CoreGraphics uses bottom-left origin (y increases upward). Menu bar is at the top.
#[cfg(target_os = "macos")]
fn would_move_into_menu_bar(_dx: i32, dy: i32) -> bool {
    use mouse_position::mouse_position::Mouse;
    let pos = Mouse::get_mouse_position();
    let (_, y) = match pos {
        Mouse::Position { x, y } => (x, y),
        Mouse::Error => return false,
    };
    let new_y = y.saturating_add(dy);
    let top = match main_display_top_y() {
        Some(t) => t,
        None => return false,
    };
    new_y > (top - MENU_BAR_AVOID_HEIGHT)
}

#[cfg(target_os = "macos")]
fn main_display_top_y() -> Option<i32> {
    unsafe {
        let lib = libc::dlopen(
            c"/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics".as_ptr(),
            libc::RTLD_NOW,
        );
        if lib.is_null() {
            return None;
        }
        let main_display = libc::dlsym(lib, c"CGMainDisplayID".as_ptr());
        let bounds_fn = libc::dlsym(lib, c"CGDisplayBounds".as_ptr());
        if main_display.is_null() || bounds_fn.is_null() {
            libc::dlclose(lib);
            return None;
        }
        type MainDisplayFn = extern "C" fn() -> u32;
        type BoundsFn = extern "C" fn(u32) -> CGRect;
        #[repr(C)]
        struct CGRect {
            x: libc::c_double,
            y: libc::c_double,
            w: libc::c_double,
            h: libc::c_double,
        }
        let main_display_fn: MainDisplayFn = std::mem::transmute(main_display);
        let bounds_fn_typed: BoundsFn = std::mem::transmute(bounds_fn);
        let main_id = main_display_fn();
        let bounds = bounds_fn_typed(main_id);
        libc::dlclose(lib);
        Some((bounds.y + bounds.h) as i32)
    }
}

/// Detects whether a fullscreen normal-layer window or screen-sharing session is active on macOS.
#[cfg(target_os = "macos")]
fn is_fullscreen_or_screen_sharing() -> bool {
    use core_foundation::array::CFArray;
    use core_foundation::base::{CFType, TCFType};
    use core_foundation::dictionary::CFDictionary;
    use core_foundation::number::CFNumber;
    use core_foundation::string::CFString;
    use std::ffi::c_void;
    use std::sync::OnceLock;

    const K_CG_WINDOW_LIST_OPTION_ON_SCREEN_ONLY: u32 = 1 << 0;
    const K_CG_WINDOW_LIST_EXCLUDE_DESKTOP_ELEMENTS: u32 = 1 << 4;
    const K_CG_NULL_WINDOW_ID: u32 = 0;

    #[repr(C)]
    struct CGRect {
        x: libc::c_double,
        y: libc::c_double,
        w: libc::c_double,
        h: libc::c_double,
    }

    type GetActiveDisplayListFn = extern "C" fn(u32, *mut u32, *mut u32) -> i32;
    type DisplayBoundsFn = extern "C" fn(u32) -> CGRect;
    type WindowListCopyFn = extern "C" fn(u32, u32) -> *const c_void;

    struct CgApi {
        active_displays: GetActiveDisplayListFn,
        display_bounds: DisplayBoundsFn,
        window_list: WindowListCopyFn,
    }

    static API: OnceLock<Option<CgApi>> = OnceLock::new();
    let Some(api) = API.get_or_init(|| unsafe {
        let lib = libc::dlopen(
            c"/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics".as_ptr(),
            libc::RTLD_NOW,
        );
        if lib.is_null() {
            return None;
        }
        let d_sym = libc::dlsym(lib, c"CGGetActiveDisplayList".as_ptr());
        let b_sym = libc::dlsym(lib, c"CGDisplayBounds".as_ptr());
        let w_sym = libc::dlsym(lib, c"CGWindowListCopyWindowInfo".as_ptr());
        if d_sym.is_null() || b_sym.is_null() || w_sym.is_null() {
            libc::dlclose(lib);
            return None;
        }
        Some(CgApi {
            active_displays: std::mem::transmute::<*mut c_void, GetActiveDisplayListFn>(d_sym),
            display_bounds: std::mem::transmute::<*mut c_void, DisplayBoundsFn>(b_sym),
            window_list: std::mem::transmute::<*mut c_void, WindowListCopyFn>(w_sym),
        })
    }) else {
        return false;
    };

    let mut displays = [0u32; 8];
    let mut display_count: u32 = 0;
    let display_rects: Vec<RectF> =
        if (api.active_displays)(displays.len() as u32, displays.as_mut_ptr(), &mut display_count)
            == 0
        {
            displays[..display_count.min(displays.len() as u32) as usize]
                .iter()
                .map(|&id| {
                    let b = (api.display_bounds)(id);
                    RectF {
                        x: b.x,
                        y: b.y,
                        w: b.w,
                        h: b.h,
                    }
                })
                .collect()
        } else {
            Vec::new()
        };

    let raw_list = (api.window_list)(
        K_CG_WINDOW_LIST_OPTION_ON_SCREEN_ONLY | K_CG_WINDOW_LIST_EXCLUDE_DESKTOP_ELEMENTS,
        K_CG_NULL_WINDOW_ID,
    );
    if raw_list.is_null() {
        return false;
    }

    let list: CFArray<CFDictionary<CFString, CFType>> =
        unsafe { CFArray::wrap_under_create_rule(raw_list as _) };

    let key_layer = CFString::from_static_string("kCGWindowLayer");
    let key_owner = CFString::from_static_string("kCGWindowOwnerName");
    let key_owner_pid = CFString::from_static_string("kCGWindowOwnerPID");
    let key_name = CFString::from_static_string("kCGWindowName");
    let key_bounds = CFString::from_static_string("kCGWindowBounds");
    let key_alpha = CFString::from_static_string("kCGWindowAlpha");
    let key_x = CFString::from_static_string("X");
    let key_y = CFString::from_static_string("Y");
    let key_w = CFString::from_static_string("Width");
    let key_h = CFString::from_static_string("Height");
    let self_pid = std::process::id() as i64;

    for i in 0..list.len() {
        let Some(dict) = list.get(i) else {
            continue;
        };

        if let Some(pid_ref) = dict.find(&key_owner_pid) {
            if let Some(pid_num) = pid_ref.downcast::<CFNumber>() {
                if pid_num.to_i64() == Some(self_pid) {
                    continue;
                }
            }
        }

        if let Some(alpha_ref) = dict.find(&key_alpha) {
            if let Some(alpha_num) = alpha_ref.downcast::<CFNumber>() {
                if alpha_num.to_f64().is_some_and(|a| a <= 0.01) {
                    continue;
                }
            }
        }

        let owner_name = dict
            .find(&key_owner)
            .and_then(|v| v.downcast::<CFString>())
            .map(|s| s.to_string())
            .unwrap_or_default();
        let window_name = dict
            .find(&key_name)
            .and_then(|v| v.downcast::<CFString>())
            .map(|s| s.to_string())
            .unwrap_or_default();

        if is_screen_sharing_window(&owner_name, &window_name) {
            return true;
        }

        let layer = dict
            .find(&key_layer)
            .and_then(|v| v.downcast::<CFNumber>())
            .and_then(|n| n.to_i64())
            .unwrap_or(-1);
        if layer != 0 || owner_name == "Finder" || owner_name == "Dock" {
            continue;
        }

        if display_rects.is_empty() {
            continue;
        }

        let bounds = dict
            .find(&key_bounds)
            .and_then(|v| v.downcast::<CFDictionary>())
            .and_then(|b| unsafe {
                let x = CFType::wrap_under_get_rule(*b.find(key_x.as_CFTypeRef())?)
                    .downcast::<CFNumber>()?
                    .to_f64()?;
                let y = CFType::wrap_under_get_rule(*b.find(key_y.as_CFTypeRef())?)
                    .downcast::<CFNumber>()?
                    .to_f64()?;
                let w = CFType::wrap_under_get_rule(*b.find(key_w.as_CFTypeRef())?)
                    .downcast::<CFNumber>()?
                    .to_f64()?;
                let h = CFType::wrap_under_get_rule(*b.find(key_h.as_CFTypeRef())?)
                    .downcast::<CFNumber>()?
                    .to_f64()?;
                Some(RectF { x, y, w, h })
            });

        if let Some(win_rect) = bounds {
            if display_rects
                .iter()
                .any(|&disp| is_rect_covering_display(win_rect, disp))
            {
                return true;
            }
        }
    }

    false
}

#[cfg(not(target_os = "macos"))]
fn is_fullscreen_or_screen_sharing() -> bool {
    false
}

/// Seconds since last user input (mouse/keyboard). Returns a large value if unknown or unsupported.
#[cfg(target_os = "macos")]
fn seconds_since_last_user_input() -> f64 {
    use std::sync::OnceLock;
    type CGEventSourceSecondsFn = extern "C" fn(i32, u32) -> libc::c_double;
    const K_CG_EVENT_SOURCE_STATE_HID_SYSTEM_STATE: i32 = 1;
    const K_CG_ANY_INPUT_EVENT_TYPE: u32 = u32::MAX;

    static FN_PTR: OnceLock<Option<CGEventSourceSecondsFn>> = OnceLock::new();
    let func = FN_PTR.get_or_init(|| unsafe {
        let lib = libc::dlopen(
            c"/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics".as_ptr(),
            libc::RTLD_NOW,
        );
        if lib.is_null() {
            return None;
        }
        let sym = libc::dlsym(
            lib,
            c"CGEventSourceSecondsSinceLastEventType".as_ptr(),
        );
        if sym.is_null() {
            libc::dlclose(lib);
            return None;
        }
        Some(std::mem::transmute::<*mut libc::c_void, CGEventSourceSecondsFn>(sym))
    });

    let Some(f) = func else {
        return 999.0;
    };
    let secs = f(
        K_CG_EVENT_SOURCE_STATE_HID_SYSTEM_STATE,
        K_CG_ANY_INPUT_EVENT_TYPE,
    );
    if secs < 0.0 || secs.is_nan() {
        999.0
    } else {
        secs
    }
}

#[cfg(not(target_os = "macos"))]
fn seconds_since_last_user_input() -> f64 {
    999.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_running_toggles_is_running() {
        set_running(false);
        assert!(!is_running());
        set_running(true);
        assert!(is_running());
        set_running(false);
        assert!(!is_running());
    }

    #[test]
    fn cancel_and_clear_cancelled_affect_loop() {
        clear_cancelled();
        cancel();
        clear_cancelled();
    }

    #[test]
    fn start_then_stop_leaves_running_false() {
        set_running(false);
        assert!(!is_running());
        set_running(true);
        assert!(is_running());
        set_running(false);
        assert!(!is_running());
    }

    /// Documents contract: UI relies on is_running() matching actual state.
    /// stop_stay_active (commands) must call set_running(false) so tray/menu stay in sync.
    #[test]
    fn running_state_is_single_source_of_truth() {
        set_running(false);
        assert!(!is_running(), "initial state must be not running");
        set_running(true);
        assert!(is_running(), "after start, is_running() must be true for tray/menu");
        set_running(false);
        assert!(!is_running(), "after stop, is_running() must be false for tray/menu");
    }

    #[test]
    fn tracker_starts_paused_when_user_recently_active_and_resumes_after_threshold() {
        let t0 = Instant::now();
        let mut tracker = HumanActivityTracker::new(t0, 2.0, 60);
        assert!(tracker.paused);

        let t_still_idle = t0 + Duration::from_secs(30);
        assert!(tracker.poll(t_still_idle, 32.0));

        let t_resumed = t0 + Duration::from_secs(60);
        assert!(!tracker.poll(t_resumed, 62.0));
    }

    #[test]
    fn tracker_ignores_self_simulated_input_within_grace_window() {
        let t0 = Instant::now();
        let mut tracker = HumanActivityTracker::new(t0, 100.0, 60);
        assert!(!tracker.paused);

        // Simulated activity at t=60s resets macOS HID idle timer to ~0.1s.
        let t_sim = t0 + Duration::from_secs(60);
        tracker.record_simulation(t_sim);

        // 500ms later (sys_idle = 0.4s => event_at = t_sim + 100ms <= t_sim + 500ms) -> ignored.
        let t_poll1 = t_sim + Duration::from_millis(500);
        assert!(!tracker.poll(t_poll1, 0.4));

        // 10s later (interval < threshold=60s), sys_idle is 10.0s => event_at = t_sim -> still ignored.
        let t_poll2 = t_sim + Duration::from_secs(10);
        assert!(!tracker.poll(t_poll2, 10.0));
    }

    #[test]
    fn tracker_pauses_immediately_on_human_input_after_simulation_grace() {
        let t0 = Instant::now();
        let mut tracker = HumanActivityTracker::new(t0, 100.0, 60);

        let t_sim = t0 + Duration::from_secs(60);
        tracker.record_simulation(t_sim);

        // Human moves mouse at t=65s (well after 500ms grace), sys_idle=0.2s at t=65.2s.
        let t_human = t_sim + Duration::from_secs(5) + Duration::from_millis(200);
        assert!(tracker.poll(t_human, 0.2));

        // Remains paused until 60s after that human input.
        assert!(tracker.poll(t_sim + Duration::from_secs(64), 59.0));
        assert!(!tracker.poll(t_sim + Duration::from_secs(66), 61.0));
    }

    #[test]
    fn tracker_handles_large_idle_without_underflow() {
        let t0 = Instant::now();
        let mut tracker = HumanActivityTracker::new(t0, 1_000_000.0, 60);
        assert!(!tracker.paused);
        assert!(!tracker.poll(t0 + Duration::from_secs(1), 999_999.0));
    }

    #[test]
    fn simple_rng_produces_distinct_values_in_bounds() {
        let mut rng = SimpleRng::from_seed(42);
        let values: Vec<u64> = (0..16).map(|_| rng.range_inclusive(1, 1000)).collect();
        assert!(values.iter().all(|&v| (1..=1000).contains(&v)));
        let first = values[0];
        assert!(values.iter().any(|&v| v != first));
    }

    #[test]
    fn humanized_rhythm_alternates_bursts_and_rest_pauses() {
        let config = AutomationConfig {
            interval_min_sec: 10,
            interval_max_sec: 10,
            random_interval: false,
            move_pixels_min: 1,
            move_pixels_max: 3,
            simulate_move: true,
            zen_jiggle: true,
            simulate_click: false,
            click_button: "left".to_string(),
            prevent_sleep: true,
            pause_on_user_activity: true,
            idle_resume_sec: 60,
            humanized_mode: true,
            avoid_fullscreen: true,
        };
        let mut rng = SimpleRng::from_seed(7);
        let mut rhythm = HumanizedRhythm::new(&mut rng);
        let delays: Vec<u64> = (0..10).map(|_| rhythm.next_delay_secs(&config, &mut rng)).collect();
        // Should contain at least one burst delay (<= 12s) and at least one rest pause (>= 20s).
        assert!(delays.iter().any(|&d| d <= 12), "expected burst delay in {:?}", delays);
        assert!(delays.iter().any(|&d| d >= 20), "expected rest pause in {:?}", delays);
    }

    #[test]
    fn smooth_move_steps_sum_to_exact_displacement() {
        let steps = compute_smooth_move_steps(10, -6, 2, 5);
        assert_eq!(steps.len(), 5);
        let sum_x: i32 = steps.iter().map(|s| s.0).sum();
        let sum_y: i32 = steps.iter().map(|s| s.1).sum();
        assert_eq!((sum_x, sum_y), (10, -6));

        let single = compute_smooth_move_steps(3, 2, 1, 1);
        assert_eq!(single, vec![(3, 2)]);
    }

    #[test]
    fn fullscreen_and_screen_sharing_matchers_are_conservative() {
        let display = RectF {
            x: 0.0,
            y: 0.0,
            w: 1440.0,
            h: 900.0,
        };
        assert!(is_rect_covering_display(
            RectF {
                x: 0.0,
                y: 0.0,
                w: 1440.0,
                h: 900.0
            },
            display
        ));
        // Maximized window below menu bar and above Dock must not trigger fullscreen.
        assert!(!is_rect_covering_display(
            RectF {
                x: 0.0,
                y: 25.0,
                w: 1440.0,
                h: 810.0
            },
            display
        ));
        assert!(is_screen_sharing_window("Screen Sharing", "Mac"));
        assert!(is_screen_sharing_window("zoom.us", "Zoom Share Status"));
        assert!(!is_screen_sharing_window("Google Chrome", "GitHub"));
    }

    #[test]
    fn movement_delta_is_bidirectional_and_within_bounds() {
        let mut rng = SimpleRng::from_seed(12345);
        let deltas: Vec<(i32, i32)> = (0..64)
            .map(|_| compute_movement_delta(1, 3, &mut rng))
            .collect();
        assert!(deltas.iter().all(|&(dx, dy)| (1..=3).contains(&dx.abs()) && (1..=3).contains(&dy.abs())));
        assert!(deltas.iter().any(|&(dx, _)| dx > 0));
        assert!(deltas.iter().any(|&(dx, _)| dx < 0));
        assert!(deltas.iter().any(|&(_, dy)| dy > 0));
        assert!(deltas.iter().any(|&(_, dy)| dy < 0));
    }

    #[test]
    fn zen_jiggle_steps_have_zero_net_displacement() {
        let [(ox, oy), (bx, by)] = compute_zen_jiggle_steps(2, -3);
        assert_eq!((ox + bx, oy + by), (0, 0));
    }
}
