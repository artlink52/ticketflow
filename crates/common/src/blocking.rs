use std::num::NonZeroUsize;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::{AcquireError, Semaphore};
use tokio::task::JoinError;

#[derive(Clone)]
pub struct BlockingExecutor {
    semaphore: Arc<Semaphore>
}

impl BlockingExecutor {
    pub fn new(max_concurrent: NonZeroUsize) -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(max_concurrent.get()))
        }
    }

    pub async fn execute<F, T>(
        &self,
        operation: F,
    ) -> Result<T, BlockingError>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let permit = Arc::clone(&self.semaphore)
            .acquire_owned()
            .await?;

        let result = tokio::task::spawn_blocking(move || {
            let _permit = permit;
            operation()
        })
            .await?;

        Ok(result)

    }
}

#[derive(Debug, Error)]
pub enum BlockingError {
    #[error("blocking executor semaphore closed")]
    SemaphoreClosed(#[from] AcquireError),

    #[error("blocking task failed")]
    TaskFailed(#[from] JoinError),
}