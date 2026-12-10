//! Throttling for progress streams: a phase made of thousands of tiny units (an
//! instance's assets, a per-chunk download) would otherwise flood the socket and
//! every front-end drawing it.

use std::sync::Mutex;

use proto::game::{JavaInstallPhase, JavaInstallProgress, ProvisionPhase, ProvisionProgress};
use proto::plugin::PluginRunProgress;

/// Below this ratio delta a progress update is dropped, matching Modrinth's
/// `emit_loading` (0.5%).
const PROGRESS_EPSILON: f64 = 0.005;

pub(super) trait Coalescible {
    /// A change forces a forward, so the label switches promptly.
    type Phase: Copy + PartialEq + Send;
    fn phase(&self) -> Self::Phase;
    /// Overall completion, `0.0..=1.0`.
    fn ratio(&self) -> f64;
}

impl Coalescible for ProvisionProgress {
    type Phase = ProvisionPhase;
    fn phase(&self) -> ProvisionPhase {
        self.phase
    }
    fn ratio(&self) -> f64 {
        ProvisionProgress::ratio(self)
    }
}

impl Coalescible for JavaInstallProgress {
    type Phase = JavaInstallPhase;
    fn phase(&self) -> JavaInstallPhase {
        self.phase
    }
    fn ratio(&self) -> f64 {
        JavaInstallProgress::ratio(self)
    }
}

impl Coalescible for PluginRunProgress {
    type Phase = ();
    fn phase(&self) {}
    fn ratio(&self) -> f64 {
        match self.total {
            0 => 0.0,
            total => self.current as f64 / total as f64,
        }
    }
}

/// Forward an update only when its phase changes, its ratio advances past
/// `PROGRESS_EPSILON`, or it is terminal.
pub(super) fn coalesce_progress<P, F>(emit: F) -> impl Fn(&P) + Send + Sync
where
    P: Coalescible,
    F: Fn(&P) + Send + Sync,
{
    let state = Mutex::new(None::<(P::Phase, f64)>);
    move |p: &P| {
        let ratio = p.ratio();
        let mut last = state.lock().unwrap();
        let forward = match *last {
            Some((phase, sent)) => {
                phase != p.phase() || ratio >= 1.0 || (ratio - sent).abs() > PROGRESS_EPSILON
            }
            None => true,
        };
        if forward {
            *last = Some((p.phase(), ratio));
            drop(last);
            emit(p);
        }
    }
}
