use held::{locked::Locked, tasks::{Ended, Tasks}};
use std::{convert::Infallible, num::NonZeroUsize, sync::Arc, time::Duration};
#[tokio::test(start_paused = true)]
async fn a_dead_task_is_reported() {
    let heard = Arc::new(Locked::new(Vec::new()));
    let to = Arc::clone(&heard);
    let mut tasks = Tasks::new(NonZeroUsize::MAX, move |name, end| to.with(|h| h.push((name, match end { Ended::Failed(e) => e.to_string(), other => format!("{other:?}") }))));
    tasks.spawn("panics", |_| async { if true { panic!("in the task") } Ok::<(), Infallible>(()) }).await;
    tasks.spawn("fails", |_| async { Err("no disk") }).await;
    tasks.spawn("ends", |_| async { Ok::<(), Infallible>(()) }).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    tasks.spawn("waits", |_| async { std::future::pending::<()>().await; Ok::<(), Infallible>(()) }).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    drop(tasks);
    tokio::time::sleep(Duration::from_secs(1)).await;
    let mut heard = heard.with(std::mem::take);
    heard.sort();
    assert_eq!(heard, [("fails", "no disk".to_owned()), ("panics", "Panicked".to_owned()), ("waits", "Stopped".to_owned())], "nobody heard");
}
