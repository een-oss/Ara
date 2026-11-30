//! Desktop mission runner. Same persisted budgets/retries/audit state machine.
//! Runs local models only; no cloud calls or implicit external tool grants.
use crate::engine::Engine;
use ara_core_api::{AraError, AraResult};
use ara_missions::{Budget, Mission, MissionStore, Status, StepOutcome};
use ara_scheduler::{Recurrence, SchedulerStore};
use std::path::Path;
use std::sync::Mutex;

pub struct Tasks {
    missions: MissionStore,
    scheduler: SchedulerStore,
    lock: Mutex<()>,
    /// What the user asked for when they stopped the running step.
    stop_intent: Mutex<Option<Status>>,
}
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
impl Tasks {
    pub fn open(home: &Path) -> AraResult<Self> {
        let key = crate::keystore::load_or_create(home)?;
        Ok(Self {
            missions: MissionStore::open_encrypted(home.join("missions"), key)?,
            scheduler: SchedulerStore::open_encrypted(home.join("scheduler"), key)?,
            lock: Mutex::new(()),
            stop_intent: Mutex::new(None),
        })
    }
    pub fn create(
        &self,
        goal: &str,
        steps: u32,
        minutes: u32,
        delay: u32,
        repeat: bool,
    ) -> AraResult<()> {
        self.create_in(goal, "general", steps, minutes, delay, repeat)
    }
    /// Create a mission that runs in a specialist persona.
    #[allow(clippy::too_many_arguments)]
    pub fn create_in(
        &self,
        goal: &str,
        persona: &str,
        steps: u32,
        minutes: u32,
        delay: u32,
        repeat: bool,
    ) -> AraResult<()> {
        let _lock = self
            .lock
            .lock()
            .map_err(|_| AraError::Internal("task lock".into()))?;
        let budget = Budget::new(steps, minutes as u64 * 60_000)?;
        let now = now();
        if delay == 0 {
            self.missions.create(goal, persona, budget, now)?;
        } else {
            self.scheduler.create(
                goal,
                persona,
                steps,
                budget.max_duration_ms,
                now + delay as u64 * 60_000,
                if repeat {
                    Recurrence::Repeating(86_400_000)
                } else {
                    Recurrence::Once
                },
                now,
            )?;
        }
        Ok(())
    }
    /// Create a task now and return its id. Event rules need the id: the rule
    /// records which task it started.
    pub fn create_now(&self, goal: &str, persona: &str, steps: u32, minutes: u32) -> AraResult<String> {
        let _lock = self
            .lock
            .lock()
            .map_err(|_| AraError::Internal("task lock".into()))?;
        let budget = Budget::new(steps, minutes as u64 * 60_000)?;
        let m = self.missions.create(goal, persona, budget, now())?;
        Ok(m.id)
    }
    pub fn list(&self) -> AraResult<Vec<Mission>> {
        self.missions.list()
    }
    /// The task list the user sees: archived tasks only when asked for.
    pub fn list_visible(&self, include_archived: bool) -> AraResult<Vec<Mission>> {
        Ok(self
            .missions
            .list()?
            .into_iter()
            .filter(|m| include_archived || !m.archived)
            .collect())
    }
    pub fn set_archived(&self, id: &str, archived: bool) -> AraResult<()> {
        let _lock = self
            .lock
            .lock()
            .map_err(|_| AraError::Internal("task lock".into()))?;
        self.missions.set_archived(id, archived, now())?;
        Ok(())
    }
    pub fn retry(&self, id: &str) -> AraResult<()> {
        let _lock = self
            .lock
            .lock()
            .map_err(|_| AraError::Internal("task lock".into()))?;
        self.missions.retry(id, now())?;
        Ok(())
    }
    pub fn set_status(&self, id: &str, status: Status) -> AraResult<()> {
        let _lock = self
            .lock
            .lock()
            .map_err(|_| AraError::Internal("task lock".into()))?;
        self.missions.set_status(id, status, now())?;
        Ok(())
    }
    pub fn detail(&self, id: &str) -> AraResult<String> {
        let m = self.missions.get(id)?;
        let mut s = format!(
            "{}\n{:?}: {}/{}\n{}\n",
            m.goal, m.status, m.steps_done, m.budget.max_steps, m.progress
        );
        for p in m.plan {
            s.push_str(&format!(
                "\n[{}] {}",
                if p.done { "x" } else { " " },
                p.description
            ));
        }
        if let Some(r) = m.result {
            s.push_str(&format!("\n\n{r}"));
        }
        s.push_str("\n\nAudit:\n");
        for entry in self.missions.audit_log(id)? {
            s.push_str(&format!("{entry}\n"));
        }
        Ok(s)
    }
    pub fn scheduled(&self) -> AraResult<String> {
        let mut s = String::new();
        for t in self.scheduler.list()?.into_iter().filter(|t| t.enabled) {
            s.push_str(&format!(
                "{}: {} | next Unix ms {}\n",
                t.id, t.goal, t.next_fire_ms
            ));
        }
        Ok(s)
    }
    pub fn pause_without_model(&self) -> AraResult<()> {
        let _lock = self
            .lock
            .lock()
            .map_err(|_| AraError::Internal("task lock".into()))?;
        for m in self
            .missions
            .list()?
            .into_iter()
            .filter(|m| m.status == Status::Running)
        {
            self.missions.set_status(&m.id, Status::Paused, now())?;
        }
        Ok(())
    }
    pub fn tick(
        &self,
        engine: &Engine,
        model: &str,
        cancel: &ara_core_api::CancellationToken,
    ) -> AraResult<()> {
        let _lock = self
            .lock
            .lock()
            .map_err(|_| AraError::Internal("task lock".into()))?;
        let now = now();
        for req in self.scheduler.due_requests(now)? {
            let m = self.missions.create(
                &req.goal,
                &req.persona,
                Budget::new(req.max_steps, req.max_duration_ms)?,
                now,
            )?;
            self.scheduler.fire(&req.task_id, now, &m.id)?;
        }
        // One bounded step per cycle, no runaway parallel generations.
        if let Some(m) = self
            .missions
            .list()?
            .into_iter()
            .find(|m| m.status == Status::Running && m.pending.is_empty())
        {
            let mut stopped = false;
            let stepped = self.missions.step(&m.id, now, &mut |m| {
                let planning = m.steps_done == 1 && m.plan.is_empty();
                let prompt = if planning { format!("Goal: {}\nBreak this into 3 to 6 short ordered steps. Reply PLAN: then one step per line.", m.goal) }
                    else { format!("Goal: {}\nStep {} of {}\nRecent progress:\n{}\nDo the next useful step using only your local knowledge and available pure tools. No internet or external actions. Start DONE: only when the goal is achieved, with the full result. Otherwise summarize progress.", m.goal, m.steps_done, m.budget.max_steps, m.recent.iter().map(|r| r.note.as_str()).collect::<Vec<_>>().join("\n")) };
                match engine.agent_turn_persona(model, &prompt, cancel, &m.persona) {
                    Ok(text) if planning => StepOutcome::Plan { steps: text.trim_start_matches("PLAN:").lines().filter(|l| !l.trim().is_empty()).take(10).map(str::to_string).collect() },
                    Ok(text) => match text.strip_prefix("DONE:") { Some(r) => StepOutcome::Done { result: r.trim().into() }, None => StepOutcome::Progress { note: text } },
                    Err(AraError::Cancelled) => {
                        stopped = true;
                        StepOutcome::Progress { note: "stopped by the user".into() }
                    }
                    Err(e) => StepOutcome::Failed { reason: e.to_string() },
                }
            })?;
            if stopped {
                let wanted = self.take_stop_intent();
                self.missions.set_status(&stepped.id, wanted, now)?;
            } else if let Ok(mut slot) = self.stop_intent.lock() {
                *slot = None;
            }
        }
        Ok(())
    }
    /// Scheduled (future) tasks, for the list the user cancels from.
    pub fn schedules(&self) -> AraResult<Vec<ara_scheduler::ScheduledTask>> {
        Ok(self
            .scheduler
            .list()?
            .into_iter()
            .filter(|t| t.enabled)
            .collect())
    }
    /// Task state for the portable backup (missions, audit trails, schedules).
    pub fn export_json(&self) -> AraResult<String> {
        let _lock = self
            .lock
            .lock()
            .map_err(|_| AraError::Internal("task lock".into()))?;
        Ok(serde_json::json!({
            "missions": self.missions.export_json()?,
            "scheduler": self.scheduler.export_json()?,
        })
        .to_string())
    }
    pub fn import_json(&self, json: &str) -> AraResult<usize> {
        let _lock = self
            .lock
            .lock()
            .map_err(|_| AraError::Internal("task lock".into()))?;
        let v: serde_json::Value = serde_json::from_str(json)
            .map_err(|_| AraError::InvalidInput("corrupted task data".into()))?;
        let missions = v["missions"]
            .as_str()
            .ok_or_else(|| AraError::InvalidInput("missing missions".into()))?;
        let scheduler = v["scheduler"]
            .as_str()
            .ok_or_else(|| AraError::InvalidInput("missing schedules".into()))?;
        Ok(self.missions.import_json(missions)? + self.scheduler.import_json(scheduler)?)
    }
    /// The status a stopped step lands in. Pause and Cancel both stop the same
    /// running generation; which button the user pressed decides where it ends.
    fn take_stop_intent(&self) -> Status {
        self.stop_intent
            .lock()
            .ok()
            .and_then(|mut slot| slot.take())
            .unwrap_or(Status::Paused)
    }
    /// Records whether a stop means "pause" or "cancel" before the token fires.
    pub fn request_stop(&self, status: Status) {
        if let Ok(mut slot) = self.stop_intent.lock() {
            *slot = Some(status);
        }
    }
    pub fn cancel_schedule(&self, id: &str) -> AraResult<()> {
        let _lock = self
            .lock
            .lock()
            .map_err(|_| AraError::Internal("task lock".into()))?;
        self.scheduler.delete(id)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backup_roundtrip_restores_tasks_and_schedules() {
        let a = tempfile::tempdir().unwrap();
        let tasks = Tasks::open(a.path()).unwrap();
        tasks.create("keep me", 20, 30, 0, false).unwrap();
        tasks.create("later task", 20, 30, 15, false).unwrap();
        let backup = tasks.export_json().unwrap();
        let b = tempfile::tempdir().unwrap();
        let restored = Tasks::open(b.path()).unwrap();
        assert!(restored.import_json(&backup).unwrap() >= 2);
        assert_eq!(restored.list().unwrap().len(), 1);
        assert_eq!(restored.schedules().unwrap().len(), 1);
        assert!(restored
            .import_json("{\"missions\":\"{\\\"..\\/x.json\\\":\\\"{}\\\"}\",\"scheduler\":\"{}\"}")
            .is_err());
        assert!(restored.import_json("{}").is_err());
    }

    /// Real model, real decode loop: stop a generation that is already running
    /// and check Pause and Cancel end in different, honest states.
    #[test]
    #[ignore]
    fn real_generation_stops_in_flight_and_pause_differs_from_cancel() {
        use crate::engine::Engine;
        use ara_core_api::CancellationToken;
        use std::time::{Duration, Instant};
        let home =
            std::path::PathBuf::from(std::env::var("ARA_SMOKE_HOME").expect("ARA_SMOKE_HOME"));
        let engine = Engine::open(&home).unwrap();
        let model = "qwen2.5-0.5b-instruct-q4_k_m";
        let tasks = Tasks::open(&home).unwrap();
        let base = "Write a 100 word essay about the history of tea.";

        // Reference: one short uninterrupted generation, to show the decode loop
        // really is slower than a stopped one.
        let started = Instant::now();
        let short = engine
            .agent_turn(model, "Reply with one short sentence about tea.")
            .unwrap();
        let reference = started.elapsed();
        assert!(!short.trim().is_empty(), "reference generation was empty");

        for (label, intent) in [("pause", Status::Paused), ("cancel", Status::Cancelled)] {
            let goal = format!("{base} ({label})");
            tasks.create(&goal, 20, 30, 0, false).unwrap();
            let mission = tasks
                .list()
                .unwrap()
                .into_iter()
                .find(|m| m.goal == goal)
                .expect("created mission");
            tasks.set_status(&mission.id, Status::Running).unwrap();
            let token = CancellationToken::new();
            let fired = token.clone();
            let canceller = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(900));
                fired.cancel();
            });
            tasks.request_stop(intent);
            let started = Instant::now();
            tasks.tick(&engine, model, &token).unwrap();
            let elapsed = started.elapsed();
            canceller.join().unwrap();
            let after = tasks
                .list()
                .unwrap()
                .into_iter()
                .find(|m| m.id == mission.id)
                .unwrap();
            println!(
                "{label}: one-sentence generation took {reference:?}; the stopped step returned after {elapsed:?}; status {:?}; note {:?}",
                after.status,
                after.recent.last().map(|r| r.note.clone())
            );
            assert!(
                elapsed >= Duration::from_millis(800),
                "{label}: the stop did not land while the model was generating"
            );
            // A stopped step must come back well before an uninterrupted one would
            // have finished, otherwise the stop is not reaching the model.
            assert!(
                elapsed * 3 < reference,
                "{label}: returned after {elapsed:?}, not clearly faster than a full {reference:?}"
            );
            assert_eq!(after.status, intent, "{label}: wrong resting state");
            assert_eq!(
                after.recent.last().map(|r| r.note.as_str()),
                Some("stopped by the user")
            );
            let resume = tasks.set_status(&mission.id, Status::Running);
            if intent == Status::Cancelled {
                assert!(resume.is_err(), "a cancelled mission must be terminal");
            } else {
                resume.expect("a paused mission must be resumable");
            }
        }
    }

    #[test]
    fn stop_intent_splits_pause_from_cancel() {
        let d = tempfile::tempdir().unwrap();
        let tasks = Tasks::open(d.path()).unwrap();
        // No intent recorded (an older stop path): a stop is a pause, never a loss.
        assert_eq!(tasks.take_stop_intent(), Status::Paused);
        tasks.request_stop(Status::Cancelled);
        assert_eq!(tasks.take_stop_intent(), Status::Cancelled);
        // The intent is used once: a later stop does not inherit the old cancel.
        assert_eq!(tasks.take_stop_intent(), Status::Paused);
        tasks.request_stop(Status::Paused);
        assert_eq!(tasks.take_stop_intent(), Status::Paused);
    }

    #[test]
    fn rejected_task_backup_leaves_the_store_untouched() {
        let d = tempfile::tempdir().unwrap();
        let tasks = Tasks::open(d.path()).unwrap();
        tasks.create("existing goal", 20, 30, 0, false).unwrap();
        let before = tasks.list().unwrap().len();
        // A valid entry that sorts before the unsafe one: nothing may be written.
        let bad = "{\"missions\":\"{\\\"a.json\\\":\\\"{}\\\",\\\"../escape.json\\\":\\\"{}\\\"}\",\"scheduler\":\"{}\"}";
        assert!(tasks.import_json(bad).is_err());
        assert_eq!(tasks.list().unwrap().len(), before);
        assert!(!d.path().join("missions").join("a.json").exists());
        assert!(!d.path().parent().unwrap().join("escape.json").exists());
    }

    #[test]
    fn a_mission_keeps_the_persona_it_was_created_with() {
        let d = tempfile::tempdir().unwrap();
        let tasks = Tasks::open(d.path()).unwrap();
        tasks
            .create_in("review this function", "security", 20, 30, 0, false)
            .unwrap();
        assert_eq!(tasks.list().unwrap()[0].persona, "security");
        tasks.create("plain goal", 20, 30, 0, false).unwrap();
        assert!(tasks.list().unwrap().iter().any(|m| m.persona == "general"));
    }

    #[test]
    fn archived_tasks_hide_until_asked_and_failed_tasks_retry() {
        let d = tempfile::tempdir().unwrap();
        let tasks = Tasks::open(d.path()).unwrap();
        tasks.create("archive me", 20, 30, 0, false).unwrap();
        let m = tasks.list().unwrap().remove(0);
        assert_eq!(tasks.list_visible(false).unwrap().len(), 1);
        tasks.set_archived(&m.id, true).unwrap();
        assert!(tasks.list_visible(false).unwrap().is_empty());
        assert_eq!(tasks.list_visible(true).unwrap().len(), 1);
        tasks.set_archived(&m.id, false).unwrap();
        assert_eq!(tasks.list_visible(false).unwrap().len(), 1);
        // A cancelled mission can be retried; a running one cannot.
        tasks.set_status(&m.id, Status::Cancelled).unwrap();
        tasks.retry(&m.id).unwrap();
        assert_eq!(tasks.list().unwrap()[0].status, Status::Running);
        assert!(tasks.retry(&m.id).is_err());
    }

    #[test]
    fn persists_and_pauses_and_schedules() {
        let d = tempfile::tempdir().unwrap();
        let tasks = Tasks::open(d.path()).unwrap();
        tasks.create("test goal", 20, 30, 0, false).unwrap();
        let m = tasks.list().unwrap().remove(0);
        let raw = std::fs::read(d.path().join("missions").join(format!("{}.json", m.id))).unwrap();
        assert!(!String::from_utf8_lossy(&raw).contains("test goal"));
        tasks.set_status(&m.id, Status::Paused).unwrap();
        assert_eq!(
            Tasks::open(d.path()).unwrap().list().unwrap()[0].status,
            Status::Paused
        );
        tasks.create("later", 20, 30, 15, true).unwrap();
        assert!(tasks.scheduled().unwrap().contains("later"));
        assert!(tasks.create("bad", 0, 30, 0, false).is_err());
    }
}
