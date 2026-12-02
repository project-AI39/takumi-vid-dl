use std::future::Future;

use anyhow::Result;

use crate::core::model::Stage;
use crate::core::progress::{Completion, EventSink, Outcome, ProgressEvent, ResultData};

/// bootstrap 専用の段階実行手段。run_phase が fail-fast 制御を提供する。
/// 汎用 Step パラメータは持たない。利用者は bootstrap のみ。
pub trait PhaseRunner {
    type Context;

    fn steps() -> &'static [Stage];

    fn run<'a>(
        &'a self,
        step: Stage,
        ctx: &'a mut Self::Context,
    ) -> impl Future<Output = Result<Outcome>> + 'a;
}

/// 開始・確定・fail-fast・未実行段階の halt を発行する。
pub async fn run_phase<P: PhaseRunner>(
    ctx: &mut P::Context,
    runner: &P,
    sink: &dyn EventSink,
    partial: impl Fn(&P::Context) -> ResultData,
) -> Result<()> {
    for step in P::steps() {
        let before = partial(ctx);
        sink.emit(ProgressEvent::StepStarted { step: *step });
        let outcome = runner.run(*step, ctx).await;
        match outcome {
            Ok(Outcome::Done) => sink.emit(ProgressEvent::StepCompleted {
                step: *step,
                completion: Completion::Success,
            }),
            Ok(Outcome::Skipped) => sink.emit(ProgressEvent::StepCompleted {
                step: *step,
                completion: Completion::Skipped,
            }),
            Err(error) => {
                let message = error.to_string();
                let elapsed = before.elapsed;
                sink.emit(ProgressEvent::StepCompleted {
                    step: *step,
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
                        step: *rest,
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
