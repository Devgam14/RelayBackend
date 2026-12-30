use std::{
    str::FromStr,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use relay::{
    config::DatabaseUrl,
    database::pool::{create_pool, describe_db_error},
};
use sqlx::{
    AssertSqlSafe,
    postgres::{PgConnectOptions, PgPoolOptions},
};

fn load_database_url() -> DatabaseUrl {
    dotenvy::dotenv().ok();
    DatabaseUrl::parse(std::env::var("DATABASE_URL").ok())
        .expect("DATABASE_URL must be set to a valid PostgreSQL connection URL")
}

#[tokio::test]
async fn create_pool_times_out_for_unreachable_database() {
    let secret = "super-secret-password";
    let url = format!("postgres://postgres:{secret}@127.0.0.1:1/relay");

    let start = Instant::now();
    let error = create_pool(&url)
        .await
        .expect_err("expected connection to unreachable database to fail");
    let elapsed = start.elapsed();

    assert!(
        elapsed < Duration::from_secs(10),
        "expected bounded acquire timeout, took {elapsed:?}"
    );
    let summary = describe_db_error(&error);
    assert_eq!(summary, "database connection timed out");
    assert!(!summary.contains(secret));
}

#[tokio::test]
async fn create_pool_connects_and_runs_select_one() {
    let db_url = load_database_url();
    let pool = create_pool(db_url.expose())
        .await
        .expect("failed to connect to database via create_pool");

    assert_eq!(pool.options().get_max_connections(), 5);
    assert_eq!(pool.options().get_acquire_timeout(), Duration::from_secs(3));

    let value: i32 = sqlx::query_scalar("SELECT 1")
        .fetch_one(&pool)
        .await
        .expect("SELECT 1 failed");
    assert_eq!(value, 1);

    pool.close().await;
}

#[tokio::test]
async fn migrations_run_cleanly_on_fresh_database_and_are_repeatable() {
    let db_url = load_database_url();
    let admin_pool = create_pool(db_url.expose())
        .await
        .expect("failed to connect to admin/disposable database");

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock before unix epoch")
        .as_nanos();
    let temp_db = format!("relay_mig_test_{}_{}", std::process::id(), nanos);

    // `temp_db` only contains ASCII letters, digits, and underscores (pid + timestamp).
    sqlx::query(AssertSqlSafe(format!(r#"CREATE DATABASE "{temp_db}""#)))
        .execute(&admin_pool)
        .await
        .expect("failed to create temporary test database");

    let test_result: Result<(), String> = async {
        let temp_opts = PgConnectOptions::from_str(db_url.expose())
            .map_err(|_| "invalid postgres connect options".to_owned())?
            .database(&temp_db);
        let temp_pool = PgPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(Duration::from_secs(3))
            .connect_with(temp_opts)
            .await
            .map_err(|e| format!("failed to connect to temp db: {}", describe_db_error(&e)))?;

        let check = async {
            // First run against a fresh, empty database.
            sqlx::migrate!("./migrations")
                .run(&temp_pool)
                .await
                .map_err(|e| format!("initial migration run failed: {e}"))?;

            let tables: Vec<String> = sqlx::query_scalar(
                "SELECT tablename FROM pg_tables WHERE schemaname = 'public' ORDER BY tablename",
            )
            .fetch_all(&temp_pool)
            .await
            .map_err(|e| format!("failed to list public tables: {}", describe_db_error(&e)))?;
            let expected = vec!["_sqlx_migrations", "api_keys", "events", "organizations"];
            if tables != expected {
                return Err(format!("expected tables {expected:?}, got {tables:?}"));
            }

            let applied_ok: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations WHERE success = TRUE")
                    .fetch_one(&temp_pool)
                    .await
                    .map_err(|e| {
                        format!(
                            "failed to query _sqlx_migrations: {}",
                            describe_db_error(&e)
                        )
                    })?;
            if applied_ok != 3 {
                return Err(format!("expected 3 applied migrations, got {applied_ok}"));
            }

            // Second run verifies repeatability on an already-migrated database.
            sqlx::migrate!("./migrations")
                .run(&temp_pool)
                .await
                .map_err(|e| format!("repeated migration run failed: {e}"))?;

            let applied_after: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations WHERE success = TRUE")
                    .fetch_one(&temp_pool)
                    .await
                    .map_err(|e| {
                        format!(
                            "failed to query _sqlx_migrations after repeat: {}",
                            describe_db_error(&e)
                        )
                    })?;
            if applied_after != 3 {
                return Err(format!(
                    "expected 3 applied migrations after repeat, got {applied_after}"
                ));
            }

            Ok(())
        }
        .await;

        temp_pool.close().await;
        check
    }
    .await;

    let drop_result = sqlx::query(AssertSqlSafe(format!(
        r#"DROP DATABASE IF EXISTS "{temp_db}" WITH (FORCE)"#
    )))
    .execute(&admin_pool)
    .await;
    admin_pool.close().await;

    if let Err(err) = test_result {
        if let Err(drop_err) = drop_result {
            panic!("{err}; cleanup failed: {}", describe_db_error(&drop_err));
        }
        panic!("{err}");
    }
    drop_result.expect("failed to drop temporary test database");
}
