use std::time::Duration;

use crate::core::model::Stage;
use crate::core::result::ResultRow;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Completion {
    Success,
    Skipped,
    Aborted,
    Failed(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProgressEvent {
    StepStarted { step: Stage },
    StepCompleted { step: Stage, completion: Completion },
    ResultRow { row: ResultRow },
    Failed { message: String },
    Finished { elapsed: Duration },
    DownloadStarted { command: String },
    DownloadFinished { label: String },
}

pub trait EventSink {
    fn emit(&self, event: ProgressEvent);
}
