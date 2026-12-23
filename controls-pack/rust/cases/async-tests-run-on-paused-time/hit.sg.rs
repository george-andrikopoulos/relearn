#[tokio::test]
async fn gives_up() {
    start();
    tokio::time::sleep(Duration::from_millis(200)).await; //~ real-sleep-in-a-test
}
#[test]
fn waits_long_enough() {
    std::thread::sleep(Duration::from_millis(500)); //~ real-sleep-in-a-test
}
