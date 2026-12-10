//! Helpers for black-box tests: start one of our binaries, talk to it over
//! HTTP and send it signals, just like a user or Kubernetes would.

use std::net::TcpListener;
use std::process::{ExitStatus, Stdio};
use std::time::Duration;

use tokio::net::TcpStream;
use tokio::process::{Child, Command};
use tokio::time::{sleep, timeout};

/// A running copy of one of our binaries. Dropping it kills the process.
pub struct TestProgram {
    process: Child,
    url: String,
}

impl TestProgram {
    /// Starts `binary` on a free port and waits until it accepts connections.
    pub async fn launch(binary: &str) -> TestProgram {
        let port = free_port();
        let process = Command::new(binary)
            .env("PORT", port.to_string())
            .stdout(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .expect("could not start the program");

        wait_for_server_listening(port).await;

        TestProgram {
            process,
            url: format!("http://127.0.0.1:{port}"),
        }
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    /// Waits for `delay`, then sends SIGTERM, like Kubernetes does to stop a pod.
    pub async fn send_sigterm_after(&self, delay: Duration) {
        sleep(delay).await;
        let pid = self.process.id().expect("the program is not running");
        let status = std::process::Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .status()
            .expect("could not run kill");
        assert!(status.success(), "kill -TERM {pid} failed");
    }

    /// Waits until the program has exited and returns how it ended.
    pub async fn wait_for_exit(&mut self) -> ExitStatus {
        timeout(Duration::from_secs(5), self.process.wait())
            .await
            .expect("the program did not exit in time")
            .expect("could not wait for the program")
    }
}

/// Asks the OS for a port nobody is using right now.
fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("could not find a free port");
    listener.local_addr().expect("no local address").port()
}

async fn wait_for_server_listening(port: u16) {
    for _ in 0..30 {
        if TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
            return;
        }
        sleep(Duration::from_millis(100)).await;
    }
    panic!("nothing seems to be listening on port {port}");
}

/// Fails unless a GET to `url` succeeds within three seconds.
pub async fn assert_can_get(url: &str) {
    match timeout(Duration::from_secs(3), reqwest::get(url)).await {
        Ok(Ok(response)) => assert!(
            response.status().is_success(),
            "GET {url} answered {}",
            response.status()
        ),
        Ok(Err(err)) => panic!("GET {url} failed: {err}"),
        Err(_) => panic!("timed out waiting for GET {url}"),
    }
}

/// Fails unless a GET to `url` fails within half a second.
pub async fn assert_cant_get(url: &str) {
    match timeout(Duration::from_millis(500), reqwest::get(url)).await {
        Ok(Ok(response)) => panic!("GET {url} should fail, but answered {}", response.status()),
        Ok(Err(_)) => {}
        Err(_) => panic!("timed out waiting for GET {url} to fail"),
    }
}
