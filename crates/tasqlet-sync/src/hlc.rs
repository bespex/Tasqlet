//! Hybrid Logical Clock (A4): wall time in milliseconds, a counter for events within the same
//! millisecond or while the wall clock lags behind, and the device as tie-breaker. Ordered in that
//! sequence, so stamps of all devices form one total order, and a phone whose clock is wrong still
//! never stamps below anything it has already seen.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Hlc {
    pub wall: u64,
    pub counter: u32,
    pub device: String,
}

/// Source of new stamps for one device. Keep the last stamp across runs (it lives in the sync
/// state), so a clock that jumps back after a restart cannot reuse old stamps.
#[derive(Debug, Clone)]
pub struct Clock {
    last: Hlc,
}

impl Clock {
    pub fn new(device: impl Into<String>) -> Self {
        Self::resume(Hlc {
            wall: 0,
            counter: 0,
            device: device.into(),
        })
    }

    /// Continue after `last`, a stamp this device issued before.
    pub fn resume(last: Hlc) -> Self {
        Self { last }
    }

    pub fn last(&self) -> &Hlc {
        &self.last
    }

    pub fn device(&self) -> &str {
        &self.last.device
    }

    /// A new stamp, later than every stamp issued or observed so far.
    pub fn now(&mut self) -> Hlc {
        self.tick(wall_ms())
    }

    /// Take note of a stamp from another device, so later local stamps sort after it.
    pub fn observe(&mut self, seen: &Hlc) {
        if (seen.wall, seen.counter) > (self.last.wall, self.last.counter) {
            self.last.wall = seen.wall;
            self.last.counter = seen.counter;
        }
    }

    fn tick(&mut self, wall: u64) -> Hlc {
        if wall > self.last.wall {
            self.last.wall = wall;
            self.last.counter = 0;
        } else {
            self.last.counter += 1;
        }
        self.last.clone()
    }
}

fn wall_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stamps_always_increase_even_if_the_wall_clock_goes_back() {
        let mut c = Clock::new("a");
        let s1 = c.tick(1000);
        let s2 = c.tick(1000);
        let s3 = c.tick(500); // clock jumped back
        let s4 = c.tick(2000);
        assert!(s1 < s2 && s2 < s3 && s3 < s4);
        assert_eq!((s3.wall, s3.counter), (1000, 2));
    }

    #[test]
    fn observed_stamps_from_a_clock_ahead_push_local_stamps_after_them() {
        let mut phone = Clock::new("phone");
        let desktop = Hlc {
            wall: 9000,
            counter: 3,
            device: "desk".into(),
        };
        phone.observe(&desktop);
        let next = phone.tick(100); // phone clock far behind
        assert!(next > desktop);
        assert_eq!(next.device, "phone");
    }

    #[test]
    fn the_device_breaks_ties() {
        let a = Hlc {
            wall: 1,
            counter: 0,
            device: "a".into(),
        };
        let b = Hlc {
            wall: 1,
            counter: 0,
            device: "b".into(),
        };
        assert!(a < b);
    }
}
