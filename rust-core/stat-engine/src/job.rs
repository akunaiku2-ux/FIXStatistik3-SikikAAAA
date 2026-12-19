//! Cooperative job execution (A.7.1 `Job`): progress, cancellation, terminal
//! states.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use crate::error::EngineError;

#[derive(Debug, Clone)]
struct Snapshot {
    state: &'static str,
    progress: u8,
    stage: String,
    result: Option<Value>,
    error: Option<Value>,
}

/// Handle returned by [`Job::spawn`]; the FFI layer wraps this.
#[derive(Clone, Debug)]
pub struct Job {
    inner: Arc<Inner>,
}

#[derive(Debug)]
struct Inner {
    snapshot: Mutex<Snapshot>,
    cancel: AtomicBool,
}

/// Progress callback handed to the method body: `(progress, stage)`.
pub type ProgressFn<'a> = &'a dyn Fn(u8, &'static str);

impl Job {
    /// Run `body` on a worker thread. The body receives the cancel flag and a
    /// progress reporter and returns the method `result` or an [`EngineError`].
    pub fn spawn<F>(body: F) -> Self
    where
        F: FnOnce(&AtomicBool, ProgressFn<'_>) -> Result<Value, EngineError> + Send + 'static,
    {
        let inner = Arc::new(Inner {
            snapshot: Mutex::new(Snapshot {
                state: "queued",
                progress: 0,
                stage: "queued".into(),
                result: None,
                error: None,
            }),
            cancel: AtomicBool::new(false),
        });
        let worker = Arc::clone(&inner);
        std::thread::spawn(move || {
            if worker.cancel.load(Ordering::SeqCst) {
                set(&worker.snapshot, Snapshot {
                    state: "cancelled",
                    progress: 0,
                    stage: "cancelled before start".into(),
                    result: None,
                    error: Some(EngineError::cancelled().to_json()),
                });
                return;
            }
            set(&worker.snapshot, Snapshot {
                state: "running",
                progress: 0,
                stage: "starting".into(),
                result: None,
                error: None,
            });
            let report = |p: u8, stage: &'static str| {
                let mut s = worker.snapshot.lock().expect("job snapshot lock");
                if s.state == "running" {
                    s.progress = p.min(100);
                    s.stage = stage.to_string();
                }
            };
            let outcome = body(&worker.cancel, &report);
            let cancel = worker.cancel.load(Ordering::SeqCst);
            let snap = match (outcome, cancel) {
                (Ok(_), true) => Snapshot {
                    state: "cancelled",
                    progress: 0,
                    stage: "cancelled".into(),
                    result: None,
                    error: Some(EngineError::cancelled().to_json()),
                },
                (Ok(value), false) => Snapshot {
                    state: "succeeded",
                    progress: 100,
                    stage: "done".into(),
                    result: Some(value),
                    error: None,
                },
                (Err(e), _) if cancel || e.code == "E_CANCELLED" => Snapshot {
                    state: "cancelled",
                    progress: 0,
                    stage: "cancelled".into(),
                    result: None,
                    error: Some(if e.code == "E_CANCELLED" {
                        e.to_json()
                    } else {
                        EngineError::cancelled().to_json()
                    }),
                },
                (Err(e), _) => Snapshot {
                    state: "failed",
                    progress: 0,
                    stage: "failed".into(),
                    result: None,
                    error: Some(e.to_json()),
                },
            };
            set(&worker.snapshot, snap);
        });
        Self { inner }
    }

    /// Request cooperative cancellation; observed at the next checkpoint.
    pub fn cancel(&self) {
        self.inner.cancel.store(true, Ordering::SeqCst);
    }

    /// Current state flag for tests.
    pub fn state(&self) -> String {
        self.inner
            .snapshot
            .lock()
            .expect("job snapshot lock")
            .state
            .to_string()
    }

    /// `poll()` payload (A.7.1): `result` only after `succeeded`, `error`
    /// after `failed`/`cancelled`.
    pub fn poll_json(&self) -> Value {
        let s = self.inner.snapshot.lock().expect("job snapshot lock");
        let mut out = json!({
            "state": s.state,
            "progress": s.progress,
            "stage": s.stage,
        });
        if let Some(r) = &s.result {
            out["result"] = r.clone();
        }
        if let Some(e) = &s.error {
            out["error"] = e.clone();
        }
        out
    }

    /// Cooperative cancellation flag for method bodies.
    pub fn cancel_flag(&self) -> &AtomicBool {
        &self.inner.cancel
    }
}

fn set(mutex: &Mutex<Snapshot>, snap: Snapshot) {
    *mutex.lock().expect("job snapshot lock") = snap;
}
