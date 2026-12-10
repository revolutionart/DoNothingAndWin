//! Engine operation state shared by dialogs, Downloads and update protection.
use crate::{
    installer::{Control, Plan, Progress},
    model::Installation,
};
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::Ordering,
        mpsc::{self, Receiver, Sender, TryRecvError},
    },
};

pub enum Event {
    /// Sent by the preparing worker. `Operation::poll` keeps the plan and reports `Ready`.
    Prepared(Result<Plan, String>),
    /// The prepared plan is available from `Operation::plan`.
    Ready,
    Maintained(Installation, bool, Result<String, String>),
    Finished(Result<PathBuf, String>),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Install,
    Verify,
    Remove,
    Components,
    Update,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    Preparing,
    Ready,
    Running,
    Completed,
    Failed,
}
pub struct Worker {
    pub events: Sender<Event>,
    pub control: Control,
    pub progress: Arc<Mutex<Progress>>,
}
#[derive(Default)]
pub struct Operation {
    phase: Phase,
    kind: Kind,
    receiver: Option<Receiver<Event>>,
    // A plan lists every file of an engine. It is shared with the installing
    // worker, not copied, so the interface never stalls on a copy.
    plan: Option<Arc<Plan>>,
    installed: Option<PathBuf>,
    engine: Option<Installation>,
    control: Control,
    progress: Arc<Mutex<Progress>>,
}
impl Operation {
    pub fn busy(&self) -> bool {
        matches!(self.phase, Phase::Preparing | Phase::Running)
    }
    pub fn preparing(&self) -> bool {
        self.phase == Phase::Preparing
    }
    pub fn transferring(&self) -> bool {
        self.phase == Phase::Running
    }
    pub fn kind(&self) -> Kind {
        self.kind
    }
    pub fn plan(&self) -> Option<&Plan> {
        self.plan.as_deref()
    }
    /// The plan for a worker to install from.
    pub fn shared_plan(&self) -> Option<Arc<Plan>> {
        self.plan.clone()
    }
    pub fn plan_mut(&mut self) -> Option<&mut Plan> {
        if self.busy() {
            None
        } else {
            // No worker holds the plan while the operation is idle.
            self.plan.as_mut().map(Arc::make_mut)
        }
    }
    pub fn installed(&self) -> Option<&PathBuf> {
        self.installed.as_ref()
    }
    pub fn progress(&self) -> Progress {
        self.progress.lock().unwrap().clone()
    }
    /// The installed engine that is being updated, verified, changed or removed.
    pub fn engine(&self) -> Option<&Installation> {
        self.engine.as_ref()
    }
    /// The installation started, but stopped or failed before it was done.
    pub fn halted(&self) -> bool {
        self.phase == Phase::Failed && self.can_resume()
    }
    pub fn stop_requested(&self) -> bool {
        self.control.cancel.load(Ordering::Relaxed)
    }
    pub fn can_stop(&self) -> bool {
        self.transferring() && self.kind != Kind::Remove && !self.committed()
    }
    /// The operation is applying a verified change and can no longer be stopped.
    pub fn committed(&self) -> bool {
        self.transferring() && self.progress.lock().unwrap().committed
    }
    pub fn stop(&self) {
        if self.can_stop() {
            self.control.stop();
        }
    }
    pub fn can_resume(&self) -> bool {
        !self.busy()
            && self.kind == Kind::Install
            && self.plan.is_some()
            && self.installed.is_none()
    }
    pub fn dismiss(&mut self) -> bool {
        if self.busy() || self.kind != Kind::Install || self.installed.is_some() {
            return false;
        }
        *self = Self::default();
        true
    }
    pub fn prepare(&mut self) -> Option<Worker> {
        if self.busy() {
            return None;
        }
        *self = Self {
            phase: Phase::Preparing,
            ..Self::default()
        };
        Some(self.worker())
    }
    pub fn install(&mut self) -> Option<Worker> {
        if !self.can_resume() {
            return None;
        }
        self.phase = Phase::Running;
        Some(self.worker())
    }
    pub fn maintain(&mut self, kind: Kind, engine: Installation) -> Option<Worker> {
        if self.busy() || kind == Kind::Install {
            return None;
        }
        *self = Self {
            kind,
            phase: Phase::Running,
            engine: Some(engine),
            ..Self::default()
        };
        Some(self.worker())
    }
    fn worker(&mut self) -> Worker {
        let (events, rx) = mpsc::channel();
        self.receiver = Some(rx);
        self.control = Control::default();
        self.progress = Arc::default();
        Worker {
            events,
            control: self.control.clone(),
            progress: self.progress.clone(),
        }
    }
    pub fn poll(&mut self) -> Option<Event> {
        let event = match self.receiver.as_ref()?.try_recv() {
            Ok(event) => event,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => {
                let error = "Engine operation interrupted. You can retry manually.".to_string();
                if self.preparing() {
                    Event::Prepared(Err(error))
                } else if let Some(engine) = &self.engine {
                    Event::Maintained(engine.clone(), self.kind == Kind::Remove, Err(error))
                } else {
                    Event::Finished(Err(error))
                }
            }
        };
        self.receiver = None;
        let event = match event {
            Event::Prepared(Ok(plan)) => {
                self.plan = Some(Arc::new(plan));
                Event::Ready
            }
            event => event,
        };
        match &event {
            Event::Ready => self.phase = Phase::Ready,
            Event::Finished(Ok(path)) => {
                self.installed = Some(path.clone());
                self.phase = Phase::Completed;
            }
            Event::Maintained(_, _, Ok(_)) => self.phase = Phase::Completed,
            _ => self.phase = Phase::Failed,
        }
        Some(event)
    }
    /// Explicit render-only fixture of a stopped installation.
    pub fn preview_halted(&mut self) {
        *self = Self {
            phase: Phase::Failed,
            plan: Some(Arc::new(Plan {
                manifest: Default::default(),
                bases: vec![],
                target: PathBuf::new(),
                tags: vec![],
                selected: vec![],
            })),
            ..Self::default()
        };
        self.control.stop();
    }
    // Explicit render-only fixture; never schedules a worker or touches disk.
    pub fn preview(&mut self, kind: Kind, engine: Option<Installation>, progress: Progress) {
        *self = Self {
            phase: Phase::Running,
            kind,
            engine,
            progress: Arc::new(Mutex::new(progress)),
            ..Self::default()
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn prepared(op: &mut Operation) {
        let worker = op.prepare().unwrap();
        worker
            .events
            .send(Event::Prepared(Ok(Plan {
                manifest: crate::buildpatch::Manifest {
                    app: "UE_5.4".into(),
                    ..Default::default()
                },
                bases: vec![],
                target: PathBuf::from("destination").join("UE_5.4"),
                tags: vec![],
                selected: vec![],
            })))
            .ok()
            .unwrap();
        assert!(op.poll().is_some());
    }
    #[test]
    fn stop_keeps_resume_plan_completion_prevents_dismissal() {
        let mut op = Operation::default();
        prepared(&mut op);
        assert_eq!(
            op.plan().unwrap().target,
            PathBuf::from("destination").join("UE_5.4")
        );
        let worker = op.install().unwrap();
        assert!(op.can_stop());
        op.stop();
        assert!(
            worker
                .control
                .cancel
                .load(std::sync::atomic::Ordering::Relaxed)
        );
        assert!(!op.dismiss());
        worker
            .events
            .send(Event::Finished(Err("Stopped".into())))
            .ok()
            .unwrap();
        op.poll();
        assert!(op.can_resume());
        assert!(op.halted());
        let worker = op.install().unwrap();
        assert!(!op.halted());
        worker
            .events
            .send(Event::Finished(Ok("destination/UE_5.4".into())))
            .ok()
            .unwrap();
        op.poll();
        assert!(!op.can_resume());
        assert!(!op.dismiss());
        assert!(op.installed().is_some());
    }
    #[test]
    fn disconnected_workers_do_not_stay_busy_and_preparation_can_retry() {
        let mut op = Operation::default();
        drop(op.prepare().unwrap());
        assert!(matches!(op.poll(), Some(Event::Prepared(Err(_)))));
        assert!(!op.busy());
        assert!(!op.can_resume());
        prepared(&mut op);
        drop(op.install().unwrap());
        assert!(matches!(op.poll(), Some(Event::Finished(Err(_)))));
        assert!(op.can_resume());
        assert!(op.dismiss());
        assert!(op.plan().is_none());
    }
    #[test]
    fn maintenance_has_its_own_cancellation_and_completion_rules() {
        for kind in [Kind::Remove, Kind::Verify, Kind::Components, Kind::Update] {
            let mut op = Operation::default();
            let worker = op
                .maintain(
                    kind,
                    Installation {
                        path: "engine".into(),
                        version: "5.4.4".into(),
                        association: "5.4".into(),
                    },
                )
                .unwrap();
            assert_eq!(op.can_stop(), kind != Kind::Remove);
            assert!(!op.dismiss());
            // Past the folder swap, Stop must not be offered.
            worker.progress.lock().unwrap().committed = true;
            assert!(!op.can_stop());
            assert!(op.committed());
            op.stop();
            assert!(
                !worker
                    .control
                    .cancel
                    .load(std::sync::atomic::Ordering::Relaxed)
            );
            drop(worker);
            assert!(matches!(op.poll(), Some(Event::Maintained(_, _, Err(_)))));
            assert!(!op.busy());
            assert!(!op.can_resume());
            assert!(!op.dismiss());
        }
    }
}
