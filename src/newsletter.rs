//! Signup-only rate limiting. No work is added to cached page requests.
use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

const WINDOW: Duration = Duration::from_secs(3600);
/// Signups one address may attempt per hour. Real readers need one, maybe two.
pub const PER_IP_PER_HOUR: u32 = 5;
/// Signups accepted per hour across all visitors. Distributed bots rotate IPs, so this caps how
/// many confirmation emails a burst can trigger. Normal traffic is a few signups a day.
pub const GLOBAL_PER_HOUR: u32 = 60;

#[derive(Default)]
struct Window {
    per_ip: HashMap<String, (Instant, u32)>,
    global: Option<(Instant, u32)>,
}

#[derive(Default)]
pub struct SignupLimiter(Mutex<Window>);

impl SignupLimiter {
    /// Single-replica, bounded-memory fixed windows. Restarts reset them.
    /// Before scaling, move these counters to shared storage or the edge.
    pub fn allow(&self, key: String) -> bool {
        self.allow_with_limits(key, PER_IP_PER_HOUR, GLOBAL_PER_HOUR)
    }

    pub fn allow_with_limits(&self, key: String, per_ip: u32, global: u32) -> bool {
        let now = Instant::now();
        let mut w = self.0.lock().unwrap_or_else(|e| e.into_inner());
        w.per_ip.retain(|_, (start, _)| now.duration_since(*start) < WINDOW);
        if w.global.is_some_and(|(start, _)| now.duration_since(start) >= WINDOW) {
            w.global = None;
        }
        if w.global.is_some_and(|(_, count)| count >= global) {
            return false;
        }
        if w.per_ip.len() >= 10_000 && !w.per_ip.contains_key(&key) {
            return false;
        }
        let (_, count) = w.per_ip.entry(key).or_insert((now, 0));
        if *count >= per_ip {
            return false;
        }
        *count += 1;
        w.global.get_or_insert((now, 0)).1 += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn per_ip_and_global_caps() {
        let l = SignupLimiter::default();
        for _ in 0..PER_IP_PER_HOUR {
            assert!(l.allow("a".into()));
        }
        assert!(!l.allow("a".into()));
        let mut n = PER_IP_PER_HOUR;
        let mut ip = 0;
        while n < GLOBAL_PER_HOUR {
            assert!(l.allow(format!("ip{ip}")));
            ip += 1;
            n += 1;
        }
        assert!(!l.allow("fresh".into()), "global cap stops rotating IPs");
    }
}
