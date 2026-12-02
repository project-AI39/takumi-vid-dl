pub use crate::core::model::{Outcome, Stage, StageStatus};

pub use super::events::{Completion, EventSink, ProgressEvent};
pub use super::result::{ResultData, ResultKey, ResultRow};

#[derive(Clone, Debug, Default)]
pub struct DownloadDisplay {
    pub command: String,
    pub result: Option<String>,
}

#[derive(Clone, Debug)]
pub struct ProgressState {
    pub stages: Vec<(Stage, StageStatus)>,
    pub result: Option<ResultData>,
    pub error: Option<String>,
    pub finished: bool,
    pub download: Option<DownloadDisplay>,
}

impl Default for ProgressState {
    fn default() -> Self {
        Self {
            stages: Stage::ALL
                .iter()
                .map(|stage| (*stage, StageStatus::Pending))
                .collect(),
            result: None,
            error: None,
            finished: false,
            download: None,
        }
    }
}

impl ProgressState {
    /// イベントから状態を導く唯一の更新経路。
    pub fn apply(&mut self, event: ProgressEvent) {
        match event {
            ProgressEvent::StepStarted { step } => {
                self.set(step, StageStatus::Running);
            }
            ProgressEvent::StepCompleted { step, completion } => {
                let status = match completion {
                    Completion::Success => StageStatus::Success,
                    Completion::Skipped => StageStatus::Skipped,
                    Completion::Aborted => StageStatus::Aborted,
                    Completion::Failed(message) => StageStatus::Failed(message),
                };
                self.set(step, status);
            }
            ProgressEvent::ResultRow { row } => {
                let result = self.result.get_or_insert_with(ResultData::default);
                result.rows.push(row);
            }
            ProgressEvent::Failed { message, .. } => {
                self.error = Some(message);
            }
            ProgressEvent::Finished { elapsed } => {
                let result = self.result.get_or_insert_with(ResultData::default);
                result.elapsed = elapsed;
                self.finished = true;
            }
            ProgressEvent::DownloadStarted { command } => {
                self.download = Some(DownloadDisplay {
                    command,
                    result: None,
                });
            }
            ProgressEvent::DownloadFinished { label } => {
                if let Some(download) = &mut self.download {
                    download.result = Some(label);
                }
            }
        }
    }

    pub fn set(&mut self, stage: Stage, status: StageStatus) {
        if let Some(entry) = self.stages.iter_mut().find(|(id, _)| *id == stage) {
            entry.1 = status;
        }
    }
}
