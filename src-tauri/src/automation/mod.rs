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
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

static RUNNING: AtomicBool = AtomicBool::new(false);
static CANCELLED: AtomicBool = AtomicBool::new(false);
static PAUSED_FOR_USER_ACTIVITY: AtomicBool = AtomicBool::new(false);

pub struct AutomationConfig {
    pub interval_min_sec: u64,
    pub interval_max_sec: u64,
    pub random_interval: bool,
    pub move_pixels_min: u32,
    pub move_pixels_max: u32,
    pub simulate_move: bool,
    pub simulate_click: bool,
    pub click_button: String,
    pub prevent_sleep: bool,
    pub pause_on_user_activity: bool,
    pub idle_resume_sec: u64,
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
const MAX_CLAMPED_IDLE_SECS: f64 = 86_400.0;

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

fn pick_delay_secs(config: &AutomationConfig) -> u64 {
    if config.random_interval {
        config.interval_min_sec
            + (rand_simple()
                % (config.interval_max_sec.saturating_sub(config.interval_min_sec) + 1))
    } else {
        config.interval_min_sec
    }
}

fn perform_simulated_activity(enigo: &mut Option<enigo::Enigo>, config: &AutomationConfig) {
    let Some(enigo) = enigo.as_mut() else {
        return;
    };

    if config.simulate_move {
        let dx = if config.move_pixels_max > config.move_pixels_min {
            config.move_pixels_min as i32
                + (rand_simple() as i32
                    % (config.move_pixels_max - config.move_pixels_min + 1) as i32)
        } else {
            config.move_pixels_min as i32
        };
        let dy = if config.move_pixels_max > config.move_pixels_min {
            config.move_pixels_min as i32
                + (rand_simple() as i32
                    % (config.move_pixels_max - config.move_pixels_min + 1) as i32)
        } else {
            config.move_pixels_min as i32
        };
        #[cfg(target_os = "macos")]
        if would_move_into_menu_bar(dx, dy) {
            // Skip moves that would open the tray/menu bar.
        } else {
            let _ = enigo.move_mouse(dx, dy, enigo::Coordinate::Rel);
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = enigo.move_mouse(dx, dy, enigo::Coordinate::Rel);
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
                set_running(false);
                return;
            }
        }
    } else {
        None
    };

    let mut tracker = HumanActivityTracker::new(
        Instant::now(),
        seconds_since_last_user_input(),
        config.idle_resume_sec,
    );
    let mut was_paused = false;
    if config.pause_on_user_activity && tracker.paused {
        was_paused = true;
        set_paused_for_user_activity(true);
        on_pause_changed(true);
    }

    let mut next_action_at = Instant::now() + Duration::from_secs(pick_delay_secs(&config));

    while !CANCELLED.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(POLL_TICK_MS));
        if CANCELLED.load(Ordering::SeqCst) {
            break;
        }

        if config.pause_on_user_activity {
            let now = Instant::now();
            let paused = tracker.poll(now, seconds_since_last_user_input());
            if paused != was_paused {
                was_paused = paused;
                set_paused_for_user_activity(paused);
                on_pause_changed(paused);
                if !paused {
                    // User just became idle for the configured threshold; run one tick immediately.
                    next_action_at = now;
                }
            }
            if paused {
                continue;
            }
        }

        if Instant::now() >= next_action_at {
            if config.pause_on_user_activity {
                let paused = tracker.poll(Instant::now(), seconds_since_last_user_input());
                if paused {
                    if !was_paused {
                        was_paused = true;
                        set_paused_for_user_activity(true);
                        on_pause_changed(true);
                    }
                    continue;
                }
            }

            perform_simulated_activity(&mut enigo, &config);
            if config.simulate_move || config.simulate_click {
                tracker.record_simulation(Instant::now());
            }
            next_action_at = Instant::now() + Duration::from_secs(pick_delay_secs(&config));
        }
    }

    dev_log!("run_loop_blocking exit (cancelled)");
    set_paused_for_user_activity(false);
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
            b"/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics\0".as_ptr() as *const _,
            libc::RTLD_NOW,
        );
        if lib.is_null() {
            return None;
        }
        let main_display = libc::dlsym(lib, b"CGMainDisplayID\0".as_ptr() as *const _);
        let bounds_fn = libc::dlsym(lib, b"CGDisplayBounds\0".as_ptr() as *const _);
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

fn rand_simple() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64
        % 1000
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
            b"/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics\0".as_ptr() as *const _,
            libc::RTLD_NOW,
        );
        if lib.is_null() {
            return None;
        }
        let sym = libc::dlsym(
            lib,
            b"CGEventSourceSecondsSinceLastEventType\0".as_ptr() as *const _,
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
}
