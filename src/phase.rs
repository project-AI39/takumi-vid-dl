use std::future::Future;

use anyhow::Result;
use time::OffsetDateTime;

use crate::progress::{Completion, EventSink, Outcome, Phase, ProgressEvent, ResultData, Stage};

/// フェーズごとの段階実行手段。run_phase が共通の fail-fast 制御を提供する。
pub trait PhaseRunner {
    type Step: Copy + PartialEq + 'static;
    type Context;

    const PHASE: Phase;

    fn steps() -> &'static [Self::Step];

    /// イベント表示に使う段階identifiers。bootstrap 以外は当面ダミー値を返す。
    fn step_stage(step: Self::Step) -> Stage;

    fn run<'a>(
        &'a self,
        step: Self::Step,
        ctx: &'a mut Self::Context,
        sink: &'a dyn EventSink,
        partial: ResultData,
        now: OffsetDateTime,
    ) -> impl Future<Output = Result<Outcome>> + 'a;
}

/// 開始・確定・fail-fast・未実行段階の halt を全フェーズ共通で発行する。
pub async fn run_phase<P: PhaseRunner>(
    ctx: &mut P::Context,
    runner: &P,
    sink: &dyn EventSink,
    now: OffsetDateTime,
    partial: impl Fn(&P::Context) -> ResultData,
) -> Result<()> {
    for step in P::steps() {
        let before = partial(ctx);
        let stage = P::step_stage(*step);
        sink.emit(ProgressEvent::StepStarted {
            phase: P::PHASE,
            stage,
        });
        let outcome = runner.run(*step, ctx, sink, before.clone(), now).await;
        match outcome {
            Ok(Outcome::Done) => sink.emit(ProgressEvent::StepCompleted {
                phase: P::PHASE,
                stage,
                completion: Completion::Success,
            }),
            Ok(Outcome::Skipped) => sink.emit(ProgressEvent::StepCompleted {
                phase: P::PHASE,
                stage,
                completion: Completion::Skipped,
            }),
            Err(error) => {
                let message = error.to_string();
                let elapsed = before.elapsed;
                sink.emit(ProgressEvent::StepCompleted {
                    phase: P::PHASE,
                    stage,
                    completion: Completion::Failed(message.clone()),
                });
                for row in before.rows {
                    sink.emit(ProgressEvent::ResultRow { row });
                }
                sink.emit(ProgressEvent::Failed {
                    phase: P::PHASE,
                    message,
                });
                let index = P::steps()
                    .iter()
                    .position(|candidate| candidate == step)
                    .expect("step must be registered");
                for rest in P::steps().iter().skip(index + 1) {
                    sink.emit(ProgressEvent::StepCompleted {
                        phase: P::PHASE,
                        stage: P::step_stage(*rest),
                        completion: Completion::Aborted,
                    });
                }
                sink.emit(ProgressEvent::Finished { elapsed });
                return Err(error);
            }
        }
    }
    Ok(())
}
