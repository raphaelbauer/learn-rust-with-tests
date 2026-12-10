// Sending SIGTERM only makes sense on Unix-like systems.
#![cfg(unix)]

mod common;

use std::os::unix::process::ExitStatusExt;
use std::time::Duration;

use common::{TestProgram, assert_can_get, assert_cant_get};

const PROGRAM: &str = env!("CARGO_BIN_EXE_graceful-shutdown-v3-without-grace");
const SIGTERM: i32 = 15;

#[tokio::test]
async fn drops_in_flight_requests_when_terminated() {
    // given
    let mut program = TestProgram::launch(PROGRAM).await;
    assert_can_get(program.url()).await;

    // when
    tokio::join!(
        assert_cant_get(program.url()),
        program.send_sigterm_after(Duration::from_millis(50)),
    );

    // then
    assert_cant_get(program.url()).await;
    assert_eq!(program.wait_for_exit().await.signal(), Some(SIGTERM));
}
