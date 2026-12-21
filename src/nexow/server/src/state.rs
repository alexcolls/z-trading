use nexow_engine::EngineHandle;
use sqlx::PgPool;
use std::sync::Mutex;

pub struct AppState {
    pub engine: Mutex<Option<EngineHandle>>,
    // Connected at startup; no route queries them yet.
    #[allow(dead_code)]
    pub pool_app: PgPool,
    #[allow(dead_code)]
    pub pool_ts: PgPool,
}
