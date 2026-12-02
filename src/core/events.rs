use std::time::Duration;

use crate::core::model::Stage;
use crate::core::result::ResultRow;

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub enum Completion {
    Success,
    Skipped,
    Aborted,
    Failed(String),
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub enum ProgressEvent {
    StepStarted {
        step: Stage,
    },
    StepCompleted {
        step: Stage,
        completion: Completion,
    },
    ResultRow {
        row: ResultRow,
    },
    Failed {
        message: String,
    },
    #[serde(rename = "Finished")]
    Finished {
        #[serde(serialize_with = "serialize_duration")]
        elapsed: Duration,
    },
    DownloadStarted {
        command: String,
    },
    DownloadFinished {
        label: String,
    },
}

fn serialize_duration<S>(d: &Duration, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.serialize_u64(d.as_millis() as u64)
}

pub trait EventSink: Send + Sync {
    fn emit(&self, event: ProgressEvent);
}
