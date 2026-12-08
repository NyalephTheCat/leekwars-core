use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Mutex;
use tokio::time::Instant;

/// Spaces request starts by at least `interval`, across clones.
#[derive(Clone, Debug)]
pub(crate) struct Limiter {
    interval: Duration,
    next: Arc<Mutex<Option<Instant>>>,
}

impl Limiter {
    pub(crate) fn new(interval: Duration) -> Self {
        Limiter {
            interval,
            next: Arc::new(Mutex::new(None)),
        }
    }

    /// Waits for the next free slot and reserves it.
    pub(crate) async fn wait(&self) {
        let mut next = self.next.lock().await;
        let now = Instant::now();
        let start = match *next {
            Some(slot) if slot > now => {
                tokio::time::sleep_until(slot).await;
                slot
            }
            _ => now,
        };
        *next = Some(start + self.interval);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn spaces_requests() {
        let limiter = Limiter::new(Duration::from_millis(200));
        let t0 = Instant::now();
        for _ in 0..4 {
            limiter.wait().await;
        }
        assert_eq!(t0.elapsed(), Duration::from_millis(600));
    }
}
