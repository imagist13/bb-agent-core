use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use bb_api_types::{StartupMetricMark, StartupTimeline};

struct StartupState {
    started_at_ms: i64,
    started: Instant,
    marks: Vec<StartupMetricMark>,
}

static STARTUP_STATE: OnceLock<Mutex<Option<StartupState>>> = OnceLock::new();

fn state() -> &'static Mutex<Option<StartupState>> {
    STARTUP_STATE.get_or_init(|| Mutex::new(None))
}

pub fn start() {
    *state().lock().expect("startup metrics lock poisoned") = Some(StartupState {
        started_at_ms: bb_common::now_ms(),
        started: Instant::now(),
        marks: Vec::new(),
    });
}

pub fn mark(name: &str) {
    let mut guard = state().lock().expect("startup metrics lock poisoned");
    let Some(state) = guard.as_mut() else {
        return;
    };
    if state.marks.iter().any(|mark| mark.name == name) {
        return;
    }
    state.marks.push(StartupMetricMark {
        name: name.to_owned(),
        elapsed_ms: state.started.elapsed().as_millis() as u64,
    });
}

pub fn snapshot() -> Option<StartupTimeline> {
    state()
        .lock()
        .expect("startup metrics lock poisoned")
        .as_ref()
        .map(|state| StartupTimeline {
            started_at_ms: state.started_at_ms,
            marks: state.marks.clone(),
        })
}
