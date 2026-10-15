use std::{collections::HashMap, net::IpAddr};

use super::{AuthError, tokens::TokenHash};

#[derive(Default)]
pub(super) struct Limits {
    addresses: HashMap<IpAddr, Bucket>,
    failures: HashMap<TokenHash, (i64, u32)>,
}

struct Bucket {
    updated: i64,
    tokens: i64,
    start: i64,
    count: u32,
}

impl Limits {
    pub fn address(&mut self, address: IpAddr, now: i64) -> Result<(), AuthError> {
        self.addresses.retain(|_, bucket| now - bucket.updated < 60);
        if !self.addresses.contains_key(&address) && self.addresses.len() >= 8192 {
            return Err(AuthError::Limited);
        }
        let bucket = self.addresses.entry(address).or_insert(Bucket {
            updated: now,
            tokens: 20,
            start: now,
            count: 0,
        });
        bucket.tokens = (bucket.tokens + (now - bucket.updated).max(0)).min(20);
        bucket.updated = now;
        if now - bucket.start >= 60 {
            bucket.start = now;
            bucket.count = 0;
        }
        if bucket.tokens == 0 || bucket.count >= 60 {
            return Err(AuthError::Limited);
        }
        bucket.tokens -= 1;
        bucket.count += 1;
        Ok(())
    }

    pub fn failure_budget(&mut self, key: TokenHash, now: i64) -> Result<(), AuthError> {
        self.failures.retain(|_, (start, _)| now - *start < 60);
        if !self.failures.contains_key(&key) && self.failures.len() >= 8192 {
            return Err(AuthError::Limited);
        }
        let (_, count) = self.failures.entry(key).or_insert((now, 0));
        if *count >= 10 {
            return Err(AuthError::Limited);
        }
        Ok(())
    }

    pub fn failed(&mut self, key: TokenHash) {
        if let Some((_, count)) = self.failures.get_mut(&key) {
            *count += 1;
        }
    }
}
