use std::future::Future;

use anyhow::Result;

use crate::core::model::Stage;
use crate::core::progress::{Completion, EventSink, Outcome, ProgressEvent, ResultData};

/// フェーズごとの段階実行手段。run_phase が共通の fail-fast 制御を提供する。
pub trait PhaseRunner {
    type Step: Copy + PartialEq + 'static;
    type Context;

    fn steps() -> &'static [Self::Step];

    /// イベント表示に使う段階を返す。
    fn stage(step: Self::Step) -> Stage;

    fn run<'a>(
        &'a self,
        step: Self::Step,
        ctx: &'a mut Self::Context,
    ) -> impl Future<Output = Result<Outcome>> + 'a;
}

/// 開始・確定・fail-fast・未実行段階の halt を全フェーズ共通で発行する。
pub async fn run_phase<P: PhaseRunner>(
    ctx: &mut P::Context,
    runner: &P,
    sink: &dyn EventSink,
    partial: impl Fn(&P::Context) -> ResultData,
) -> Result<()> {
    for step in P::steps() {
        let before = partial(ctx);
        let reference = P::stage(*step);
        sink.emit(ProgressEvent::StepStarted { step: reference });
        let outcome = runner.run(*step, ctx).await;
        match outcome {
            Ok(Outcome::Done) => sink.emit(ProgressEvent::StepCompleted {
                step: reference,
                completion: Completion::Success,
            }),
            Ok(Outcome::Skipped) => sink.emit(ProgressEvent::StepCompleted {
                step: reference,
                completion: Completion::Skipped,
            }),
            Err(error) => {
                let message = error.to_string();
                let elapsed = before.elapsed;
                sink.emit(ProgressEvent::StepCompleted {
                    step: reference,
                    completion: Completion::Failed(message.clone()),
                });
                for row in before.rows {
                    sink.emit(ProgressEvent::ResultRow { row });
                }
                sink.emit(ProgressEvent::Failed { message });
                let index = P::steps()
                    .iter()
                    .position(|candidate| candidate == step)
                    .expect("step must be registered");
                for rest in P::steps().iter().skip(index + 1) {
                    sink.emit(ProgressEvent::StepCompleted {
                        step: P::stage(*rest),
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
