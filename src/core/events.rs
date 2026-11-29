use std::time::Duration;

use crate::core::progress::Stage;
use crate::core::result::{ResultKey, ResultRow};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Bootstrap,
    Download,
}

/// 段階の表示単位。bootstrap は既存の8段階、download は専用ラベルを保持する。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StepRef {
    Bootstrap(Stage),
    Download(&'static str),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DownloadIssueLevel {
    Warning,
    Error,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Completion {
    Success,
    Skipped,
    Aborted,
    Failed(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProgressEvent {
    PhaseStarted {
        phase: Phase,
    },
    StepStarted {
        phase: Phase,
        step: StepRef,
    },
    StepCompleted {
        phase: Phase,
        step: StepRef,
        completion: Completion,
    },
    ResultRow {
        row: ResultRow,
    },
    PhaseCompleted {
        phase: Phase,
        elapsed: Duration,
    },
    Failed {
        phase: Phase,
        message: String,
    },
    Finished {
        elapsed: Duration,
    },
    DownloadStarted {
        command_lines: Vec<String>,
    },
    DownloadLine {
        text: String,
        stderr: bool,
    },
    DownloadIssue {
        text: String,
        level: DownloadIssueLevel,
    },
    DownloadFinished {
        label: String,
    },
}

/// 実行ごとに変わる値を落とした比較用の形。
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EventShape {
    PhaseStarted(Phase),
    StepStarted(StepRef),
    StepCompleted(StepRef, Completion),
    ResultRow(ResultKey),
    PhaseCompleted(Phase),
    Failed(Phase, String),
    Finished,
    DownloadStarted(Vec<String>),
    DownloadLine(String, bool),
    DownloadIssue(String, DownloadIssueLevel),
    DownloadFinished(String),
}

impl ProgressEvent {
    pub fn shape(&self) -> EventShape {
        match self {
            Self::PhaseStarted { phase } => EventShape::PhaseStarted(*phase),
            Self::StepStarted { step, .. } => EventShape::StepStarted(*step),
            Self::StepCompleted {
                step, completion, ..
            } => EventShape::StepCompleted(*step, completion.clone()),
            Self::ResultRow { row } => EventShape::ResultRow(row.key),
            Self::PhaseCompleted { phase, .. } => EventShape::PhaseCompleted(*phase),
            Self::Failed { phase, message } => EventShape::Failed(*phase, message.clone()),
            Self::Finished { .. } => EventShape::Finished,
            Self::DownloadStarted { command_lines } => {
                EventShape::DownloadStarted(command_lines.clone())
            }
            Self::DownloadLine { text, stderr } => EventShape::DownloadLine(text.clone(), *stderr),
            Self::DownloadIssue { text, level } => EventShape::DownloadIssue(text.clone(), *level),
            Self::DownloadFinished { label } => EventShape::DownloadFinished(label.clone()),
        }
    }
}

pub trait EventSink {
    fn emit(&self, event: ProgressEvent);
}
