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
        let _lock = self
            .lock
            .lock()
            .map_err(|_| AraError::Internal("task lock".into()))?;
        let budget = Budget::new(steps, minutes as u64 * 60_000)?;
        let now = now();
        if delay == 0 {
            self.missions.create(goal, "general", budget, now)?;
        } else {
            self.scheduler.create(
                goal,
                "general",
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
    pub fn list(&self) -> AraResult<Vec<Mission>> {
        self.missions.list()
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
                match engine.agent_turn_with(model, &prompt, cancel) {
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
                self.missions.set_status(&stepped.id, Status::Paused, now)?;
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
