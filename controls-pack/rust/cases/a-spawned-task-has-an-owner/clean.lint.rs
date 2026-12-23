use held::tasks::Tasks;
use std::convert::Infallible;
pub async fn start(tasks: &mut Tasks) {
    tasks.spawn("consume", |_stop| async { Ok::<(), Infallible>(()) }).await;
}
