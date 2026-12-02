/// 行単位の出力先。端末への書き込みは上位層が実装し、infra はこれに渡すだけにする。
pub trait LineSink: Send + Sync {
    fn line(&self, text: &str, stderr: bool);
}
