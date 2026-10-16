use super::admission::AdmissionError;
use crate::engine::ids::PlayerId;
use std::{collections::HashMap, net::IpAddr, sync::Arc};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::{Duration, Instant};

#[derive(Debug)]
struct Window {
    start: Instant,
    count: u32,
}

#[derive(Debug, Default)]
pub(super) struct Limits {
    creators: HashMap<PlayerId, Window>,
    creation_ips: HashMap<IpAddr, Window>,
    passwords: HashMap<IpAddr, PasswordWindow>,
    failures: HashMap<PlayerId, (Instant, Arc<Semaphore>)>,
}

#[derive(Debug)]
struct PasswordWindow {
    window: Window,
    updated: Instant,
    tokens: u32,
}

fn window<Key: Eq + std::hash::Hash>(
    map: &mut HashMap<Key, Window>,
    key: Key,
    span: Duration,
) -> Result<&mut Window, AdmissionError> {
    let now = Instant::now();
    map.retain(|_, value| now.duration_since(value.start) < span);
    if !map.contains_key(&key) && map.len() >= 8192 {
        return Err(AdmissionError::Limited);
    }
    Ok(map.entry(key).or_insert(Window {
        start: now,
        count: 0,
    }))
}

impl Limits {
    pub fn creation(&mut self, player: PlayerId, ip: IpAddr) -> Result<(), AdmissionError> {
        let principal = window(&mut self.creators, player, Duration::from_secs(600))?;
        if principal.count >= 3 {
            return Err(AdmissionError::Limited);
        }
        let address = window(&mut self.creation_ips, ip, Duration::from_secs(3600))?;
        if address.count >= 128 {
            return Err(AdmissionError::Limited);
        }
        principal.count += 1;
        address.count += 1;
        Ok(())
    }

    pub fn password(
        &mut self,
        player: PlayerId,
        ip: IpAddr,
    ) -> Result<OwnedSemaphorePermit, AdmissionError> {
        let now = Instant::now();
        self.failures
            .retain(|_, (start, _)| now.duration_since(*start) < Duration::from_secs(60));
        if !self.failures.contains_key(&player) && self.failures.len() >= 8192 {
            return Err(AdmissionError::Limited);
        }
        let (_, budget) = self
            .failures
            .entry(player)
            .or_insert_with(|| (now, Arc::new(Semaphore::new(10))));
        let permit = Arc::clone(budget)
            .try_acquire_owned()
            .map_err(|_| AdmissionError::Limited)?;
        self.passwords
            .retain(|_, value| now.duration_since(value.updated) < Duration::from_secs(60));
        if !self.passwords.contains_key(&ip) && self.passwords.len() >= 8192 {
            return Err(AdmissionError::Limited);
        }
        let bucket = self.passwords.entry(ip).or_insert(PasswordWindow {
            window: Window {
                start: now,
                count: 0,
            },
            updated: now,
            tokens: 20,
        });
        let refill = u32::try_from(now.duration_since(bucket.updated).as_secs())
            .map_err(|_| AdmissionError::Unavailable)?;
        bucket.tokens = (bucket.tokens + refill).min(20);
        if refill > 0 {
            bucket.updated += Duration::from_secs(u64::from(refill));
        }
        if now.duration_since(bucket.window.start) >= Duration::from_secs(60) {
            bucket.window = Window {
                start: now,
                count: 0,
            };
        }
        if bucket.tokens == 0 || bucket.window.count >= 60 {
            return Err(AdmissionError::Limited);
        }
        bucket.tokens -= 1;
        bucket.window.count += 1;
        Ok(permit)
    }
}

#[cfg(test)]
#[path = "limit_tests.rs"]
mod tests;
