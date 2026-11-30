//! Event rules: "when this happens on this PC, run that task."
//!
//! The rules and the 15-minute cooldown floor live in `ara-events`, the same
//! crate the phone uses. This module adds the two things a desktop needs:
//!  * the rule calls the UI makes (create with a checked goal, list, delete,
//!    enable/disable), and
//!  * a [`Monitor`] that turns a stream of samples (on power, battery level,
//!    online) into the events that just happened. It is edge-triggered: a
//!    steady state produces nothing, and `battery_low` fires once and re-arms
//!    only after the battery recovers above 25% or the charger is connected.
//!
//! Nothing here starts work on its own: a due rule becomes a task only
//! through `fire_due`, which the caller runs after the monitor reports an
//! event, and the task then goes through the same `ara_missions` path and the
//! same tool permissions as one the user started by hand.

use ara_core_api::{AraError, AraResult};
use ara_events::{EventKind, EventStore, EventRule};

/// The five kinds, in the order the UI offers them.
pub const KINDS: &[&str] = &[
    "battery_low",
    "power_connected",
    "power_disconnected",
    "network_available",
    "network_lost",
];

pub fn parse_kind(s: &str) -> AraResult<EventKind> {
    Ok(match s {
        "battery_low" => EventKind::BatteryLow,
        "power_connected" => EventKind::PowerConnected,
        "power_disconnected" => EventKind::PowerDisconnected,
        "network_available" => EventKind::NetworkAvailable,
        "network_lost" => EventKind::NetworkLost,
        other => {
            return Err(AraError::InvalidInput(format!(
                "unknown event kind '{other}'"
            )))
        }
    })
}

pub fn kind_id(k: EventKind) -> &'static str {
    match k {
        EventKind::BatteryLow => "battery_low",
        EventKind::PowerConnected => "power_connected",
        EventKind::PowerDisconnected => "power_disconnected",
        EventKind::NetworkAvailable => "network_available",
        EventKind::NetworkLost => "network_lost",
    }
}

/// One moment as the poller sees it. `None` means "this machine does not
/// report that value", which never counts as a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sample {
    /// True when the machine is on mains power.
    pub on_power: Option<bool>,
    pub battery_percent: Option<u8>,
    /// True when a default route exists.
    pub online: Option<bool>,
}

/// Below this the battery counts as low; above [`REARM_PERCENT`] it re-arms.
pub const LOW_PERCENT: u8 = 20;
pub const REARM_PERCENT: u8 = 25;

/// Turns samples into events. Edge-triggered, with hysteresis on the battery
/// so a level hovering at the threshold cannot fire over and over.
#[derive(Debug, Default)]
pub struct Monitor {
    prev: Option<Sample>,
    battery_armed: bool,
}

impl Monitor {
    pub fn new() -> Self {
        Self {
            prev: None,
            battery_armed: true,
        }
    }

    /// Feed one sample; returns the events that just happened.
    pub fn observe(&mut self, now: Sample) -> Vec<EventKind> {
        let mut out = Vec::new();
        let prev = self.prev.replace(now);
        if let Some(prev) = prev {
            if let (Some(a), Some(b)) = (prev.on_power, now.on_power) {
                if a != b {
                    out.push(if b {
                        EventKind::PowerConnected
                    } else {
                        EventKind::PowerDisconnected
                    });
                }
            }
            if let (Some(a), Some(b)) = (prev.online, now.online) {
                if a != b {
                    out.push(if b {
                        EventKind::NetworkAvailable
                    } else {
                        EventKind::NetworkLost
                    });
                }
            }
        }
        // Battery: only while unplugged, only once until it recovers.
        match (now.battery_percent, now.on_power) {
            (Some(pct), Some(false)) => {
                if pct <= LOW_PERCENT && self.battery_armed {
                    self.battery_armed = false;
                    out.push(EventKind::BatteryLow);
                }
            }
            _ => {}
        }
        if now.on_power == Some(true) || now.battery_percent.map(|p| p > REARM_PERCENT) == Some(true)
        {
            self.battery_armed = true;
        }
        out
    }
}

/// Create a rule after checking what the form gave us.
pub fn create_rule(
    store: &EventStore,
    kind: &str,
    goal: &str,
    persona: &str,
    max_steps: u32,
    max_minutes: u32,
    now_ms: u64,
) -> AraResult<EventRule> {
    let kind = parse_kind(kind)?;
    let goal = check_goal(goal)?;
    let persona = if persona.trim().is_empty() {
        "general".to_string()
    } else {
        persona.trim().to_string()
    };
    store.create(
        kind,
        &goal,
        &persona,
        max_steps,
        max_minutes as u64 * 60_000,
        now_ms,
    )
}

pub fn check_goal(goal: &str) -> AraResult<String> {
    let g = goal.trim();
    if g.is_empty() {
        return Err(AraError::InvalidInput("a rule needs a goal".into()));
    }
    if g.chars().count() > ara_events::MAX_GOAL_CHARS {
        return Err(AraError::InvalidInput("that goal is too long".into()));
    }
    Ok(g.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> (std::path::PathBuf, EventStore) {
        let d = std::env::temp_dir().join(format!(
            "ara-events-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let s = EventStore::open(&d).unwrap();
        (d, s)
    }

    fn sample(on_power: Option<bool>, pct: Option<u8>, online: Option<bool>) -> Sample {
        Sample {
            on_power,
            battery_percent: pct,
            online,
        }
    }

    #[test]
    fn a_steady_state_produces_nothing_and_a_change_produces_one_event() {
        let mut m = Monitor::new();
        // The first sample only establishes the baseline.
        assert!(m.observe(sample(Some(true), Some(90), Some(true))).is_empty());
        assert!(m.observe(sample(Some(true), Some(90), Some(true))).is_empty());
        assert_eq!(
            m.observe(sample(Some(false), Some(90), Some(true))),
            vec![EventKind::PowerDisconnected]
        );
        assert_eq!(
            m.observe(sample(Some(false), Some(90), Some(false))),
            vec![EventKind::NetworkLost]
        );
        assert_eq!(
            m.observe(sample(Some(true), Some(90), Some(true))),
            vec![EventKind::PowerConnected, EventKind::NetworkAvailable]
        );
    }

    #[test]
    fn battery_low_fires_once_and_rearms_only_after_recovery() {
        let mut m = Monitor::new();
        m.observe(sample(Some(false), Some(60), Some(true)));
        assert_eq!(
            m.observe(sample(Some(false), Some(18), Some(true))),
            vec![EventKind::BatteryLow]
        );
        // Still low: no second event.
        assert!(m.observe(sample(Some(false), Some(15), Some(true))).is_empty());
        assert!(m.observe(sample(Some(false), Some(19), Some(true))).is_empty());
        // A little recovery below the re-arm level is not enough.
        assert!(m.observe(sample(Some(false), Some(22), Some(true))).is_empty());
        // Above 25 re-arms, so dropping again fires again.
        assert!(m.observe(sample(Some(false), Some(30), Some(true))).is_empty());
        assert_eq!(
            m.observe(sample(Some(false), Some(19), Some(true))),
            vec![EventKind::BatteryLow]
        );
        // Plugging in also re-arms, and charging never fires battery_low.
        m.observe(sample(Some(true), Some(19), Some(true)));
        assert!(m.observe(sample(Some(false), Some(10), Some(true))).contains(&EventKind::BatteryLow));
    }

    #[test]
    fn a_machine_that_reports_nothing_never_fires() {
        let mut m = Monitor::new();
        assert!(m.observe(Sample::default()).is_empty());
        assert!(m.observe(Sample::default()).is_empty());
    }

    #[test]
    fn rules_round_trip_and_the_goal_is_checked() {
        let (d, s) = store();
        let r = create_rule(&s, "battery_low", "  خفف السطوع  ", "", 10, 30, 1_000).unwrap();
        assert_eq!(r.goal, "خفف السطوع");
        assert_eq!(r.persona, "general");
        assert_eq!(r.max_duration_ms, 30 * 60_000);
        assert_eq!(s.list().unwrap().len(), 1);
        assert!(create_rule(&s, "battery_low", "   ", "", 10, 30, 1_000).is_err());
        assert!(create_rule(&s, "not_a_kind", "g", "", 10, 30, 1_000).is_err());
        assert!(create_rule(&s, "battery_low", &"x".repeat(2001), "", 10, 30, 1_000).is_err());
        // Disabling takes it out of the due list; deleting removes it.
        s.set_enabled(&r.id, false).unwrap();
        assert!(s.due_for(EventKind::BatteryLow, 2_000_000).unwrap().is_empty());
        s.set_enabled(&r.id, true).unwrap();
        assert_eq!(s.due_for(EventKind::BatteryLow, 2_000_000).unwrap().len(), 1);
        s.delete(&r.id).unwrap();
        assert!(s.list().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_cooldown_keeps_a_flapping_signal_from_stacking_tasks() {
        let (d, s) = store();
        let r = create_rule(&s, "network_lost", "g", "", 5, 5, 1_000).unwrap();
        let first = s.due_requests(EventKind::NetworkLost, 1_000_000).unwrap();
        assert_eq!(first.len(), 1);
        s.fire(&r.id, 1_000_000, "mission-1").unwrap();
        // Inside the 15-minute floor the same rule is not due again.
        assert!(s
            .due_requests(EventKind::NetworkLost, 1_000_000 + 60_000)
            .unwrap()
            .is_empty());
        // Past it, it is.
        assert_eq!(
            s.due_requests(EventKind::NetworkLost, 1_000_000 + ara_events::MIN_COOLDOWN_MS + 1)
                .unwrap()
                .len(),
            1
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}

// ---------------------------------------------------------------- samples

/// What this machine reports right now.
///
/// Power comes from the OS: `GetSystemPowerStatus` on Windows, the
/// `power_supply` class on Linux dev builds. `online` means "a route
/// exists": a UDP socket is connected to a documentation address
/// (192.0.2.1), which sends no packets and reaches nothing.
pub fn sample_now() -> Sample {
    let (on_power, battery_percent) = power_now();
    Sample {
        on_power,
        battery_percent,
        online: online_now(),
    }
}

pub fn online_now() -> Option<bool> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    Some(socket.connect("192.0.2.1:9").is_ok())
}

#[cfg(windows)]
fn power_now() -> (Option<bool>, Option<u8>) {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut st: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    if unsafe { GetSystemPowerStatus(&mut st) } == 0 {
        return (None, None);
    }
    // 255 is the documented "unknown" value for both fields.
    let on_power = match st.ACLineStatus {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    };
    let pct = if st.BatteryLifePercent <= 100 {
        Some(st.BatteryLifePercent)
    } else {
        None
    };
    (on_power, pct)
}

#[cfg(target_os = "linux")]
fn power_now() -> (Option<bool>, Option<u8>) {
    let mut on_power = None;
    let mut pct = None;
    let Ok(dir) = std::fs::read_dir("/sys/class/power_supply") else {
        return (None, None);
    };
    for entry in dir.flatten() {
        let path = entry.path();
        let kind = std::fs::read_to_string(path.join("type")).unwrap_or_default();
        match kind.trim() {
            "Mains" | "USB" => {
                if let Ok(v) = std::fs::read_to_string(path.join("online")) {
                    on_power = Some(v.trim() == "1");
                }
            }
            "Battery" => {
                if let Ok(v) = std::fs::read_to_string(path.join("capacity")) {
                    pct = v.trim().parse::<u8>().ok();
                }
            }
            _ => {}
        }
    }
    (on_power, pct)
}

#[cfg(not(any(windows, target_os = "linux")))]
fn power_now() -> (Option<bool>, Option<u8>) {
    (None, None)
}
