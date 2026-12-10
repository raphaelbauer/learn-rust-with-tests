//! A throwaway PostgreSQL database for tests, running in Docker.

use sqlx::PgPool;
use testcontainers::core::wait::LogWaitStrategy;
use testcontainers::core::{IntoContainerPort, WaitFor};
use testcontainers::runners::AsyncRunner;
use testcontainers::{ContainerAsync, GenericImage, ImageExt};

use crate::create_schema;

/// The official image logs this line once for a temporary server that sets up
/// the database, and once more when the real server is ready.
const READY: &str = "database system is ready to accept connections";

/// A PostgreSQL server in a Docker container, and a pool of connections to it.
///
/// The container lives as long as this value. When a test ends and drops it,
/// the container is removed.
pub struct TestDb {
    pub pool: PgPool,
    _container: ContainerAsync<GenericImage>,
}

impl TestDb {
    /// Starts a fresh database, connects to it and creates our tables.
    pub async fn start() -> TestDb {
        let container = GenericImage::new("postgres", "18-alpine")
            .with_exposed_port(5432.tcp())
            .with_wait_for(WaitFor::log(
                LogWaitStrategy::stdout_or_stderr(READY).with_times(2),
            ))
            .with_env_var("POSTGRES_PASSWORD", "postgres")
            .start()
            .await
            .expect("could not start PostgreSQL");
        let port = container
            .get_host_port_ipv4(5432)
            .await
            .expect("PostgreSQL's port is not mapped");

        let url = format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres");
        let pool = PgPool::connect(&url)
            .await
            .expect("could not connect to PostgreSQL");
        create_schema(&pool)
            .await
            .expect("could not create the tables");

        TestDb {
            pool,
            _container: container,
        }
    }
}
