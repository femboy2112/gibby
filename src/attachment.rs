//! Trusted host-local lifecycle only. This module is NOT IPC authentication.
//! Future peer/foreground authorization must precede offer(); the host
//! serializes transitions. The opaque nonce is not a substitute for that policy.

use std::fs::File;
use std::io::{self, Read};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Terminal,
    Pending,
    Native,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Lease {
    tab: String,
    epoch: u64,
    nonce: [u8; 16],
}

pub struct Slot {
    tab: String,
    epoch: u64,
    mode: Mode,
    lease: Option<Lease>,
}

impl Slot {
    pub fn new(tab: impl Into<String>) -> io::Result<Self> {
        let tab = tab.into();
        if tab.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "empty tab ID"));
        }
        Ok(Self {
            tab,
            epoch: 0,
            mode: Mode::Terminal,
            lease: None,
        })
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn offer(&mut self) -> io::Result<Lease> {
        if self.mode != Mode::Terminal {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "attachment already pending or active",
            ));
        }
        // Linux-first reference implementation. Failure leaves the slot unchanged.
        let mut nonce = [0; 16];
        File::open("/dev/urandom")?.read_exact(&mut nonce)?;
        let epoch = self.epoch.checked_add(1).ok_or_else(|| {
            io::Error::other("attachment epoch exhausted; retire tab identity")
        })?;
        let lease = Lease {
            tab: self.tab.clone(),
            epoch,
            nonce,
        };
        self.epoch = epoch;
        self.lease = Some(lease.clone());
        self.mode = Mode::Pending;
        Ok(lease)
    }

    pub fn activate(&mut self, lease: &Lease) -> bool {
        if self.mode != Mode::Pending || self.lease.as_ref() != Some(lease) {
            return false;
        }
        self.mode = Mode::Native;
        true
    }

    pub fn accepts_frame(&self, lease: &Lease) -> bool {
        self.mode == Mode::Native && self.lease.as_ref() == Some(lease)
    }

    pub fn finish(&mut self, lease: &Lease) -> bool {
        if self.mode == Mode::Terminal || self.lease.as_ref() != Some(lease) {
            return false;
        }
        self.restore();
        true
    }

    pub fn restore(&mut self) {
        self.lease = None;
        self.mode = Mode::Terminal;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_lifecycle() {
        let mut s = Slot::new("a").unwrap();
        assert_eq!(s.mode(), Mode::Terminal);
        let t = s.offer().unwrap();
        assert_eq!(s.mode(), Mode::Pending);
        assert!(!s.accepts_frame(&t));
        assert!(s.activate(&t));
        assert!(s.accepts_frame(&t));
        assert!(s.finish(&t));
        assert_eq!(s.mode(), Mode::Terminal);
        assert!(!s.accepts_frame(&t));
    }

    #[test]
    fn wrong_tab_isolation() {
        let mut a = Slot::new("a").unwrap();
        let mut b = Slot::new("b").unwrap();
        let ta = a.offer().unwrap();
        let tb = b.offer().unwrap();
        assert!(!b.activate(&ta));
        assert!(b.activate(&tb));
        assert!(!b.finish(&ta));
        assert!(b.accepts_frame(&tb));
        assert_eq!(a.mode(), Mode::Pending);
    }

    #[test]
    fn forged_nonce_rejected() {
        let mut s = Slot::new("a").unwrap();
        let t = s.offer().unwrap();
        let mut forged = t.clone();
        forged.nonce[0] ^= 1;
        assert!(!s.activate(&forged));
        assert!(s.activate(&t));
        assert!(!s.accepts_frame(&forged));
        assert!(!s.finish(&forged));
    }

    #[test]
    fn stale_lease_after_disconnect() {
        let mut s = Slot::new("a").unwrap();
        let old = s.offer().unwrap();
        assert!(s.activate(&old));
        s.restore();
        let new = s.offer().unwrap();
        assert!(new.epoch > old.epoch);
        assert!(!s.activate(&old));
        assert!(s.activate(&new));
        assert!(!s.finish(&old));
        assert!(s.accepts_frame(&new));
    }

    #[test]
    fn duplicate_offer_and_activate() {
        let mut s = Slot::new("a").unwrap();
        let t = s.offer().unwrap();
        assert!(s.offer().is_err());
        assert!(s.activate(&t));
        assert!(!s.activate(&t));
        assert!(s.offer().is_err());
    }

    #[test]
    fn pending_cancel() {
        let mut s = Slot::new("a").unwrap();
        let t = s.offer().unwrap();
        assert!(s.finish(&t));
        assert!(!s.activate(&t));
        assert_eq!(s.mode(), Mode::Terminal);
    }

    #[test]
    fn idempotent_restore() {
        let mut s = Slot::new("a").unwrap();
        s.restore();
        let t = s.offer().unwrap();
        assert!(s.activate(&t));
        s.restore();
        s.restore();
        assert_eq!(s.mode(), Mode::Terminal);
        assert!(!s.finish(&t));
    }

    #[test]
    fn reused_tab_rejects_old_lease() {
        let old = Slot::new("a").unwrap().offer().unwrap();
        let mut new = Slot::new("a").unwrap();
        let _ = new.offer().unwrap();
        assert!(!new.activate(&old));
    }

    #[test]
    fn empty_tab_rejected() {
        assert!(Slot::new("").is_err());
    }

    #[test]
    fn epoch_exhaustion_fails_closed() {
        let mut s = Slot::new("a").unwrap();
        s.epoch = u64::MAX;
        assert!(s.offer().is_err());
        assert_eq!(s.mode(), Mode::Terminal);
    }
}

#[cfg(test)]
#[path = "window_selection_probe.rs"]
mod window_selection_probe;
