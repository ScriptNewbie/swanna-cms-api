use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    // The schema came from Laravel PHP, whose `timestamp(0)` columns have no fractional seconds...
    database
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://postgres@127.0.0.1/swanna_cms_api").time_precision(0),
        )
        .apply_env(env);

    database
}
