use tracing::Level;
use tracing_subscriber::util::{SubscriberInitExt, TryInitError};

pub fn init_tracing(level: Level) -> Result<(), TryInitError> {
    tracing_subscriber::fmt()
        .with_max_level(level)
        .with_target(true)
        .with_thread_ids(true)
        .finish()
        .try_init()
}
