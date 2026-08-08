#![no_std]
//! `tpt-zero-channel`: a bounded, lock-free multi-producer / single-consumer
//! (MPSC) channel for `#![no_std]`.
//!
//! The channel is a fixed-capacity ring buffer. Producers [`send`](Sender::send)
//! without locking (a CAS'd head/tail lets many producers enqueue
//! concurrently); a single consumer [`recv`](Receiver::recv)s. When the ring is
//! full, `send` returns [`TrySendError::Full`]; when empty, `recv` returns
//! [`TryRecvError::Empty`].
//!
//! # Capacity
//!
//! The ring capacity is `N - 1` slots; one slot is reserved to distinguish
//! "full" from "empty" without an extra atomic.
//!
//! # Ordering caveat
//!
//! This release is a best-effort lock-free design using `AcqRel`/`Acquire`/
//! `Release` atomics. It is **not** verified with `loom`. `miri` is run against
//! the (single-threaded) tests in CI (see `.github/workflows/ci.yml`); a
//! production deployment should additionally run its own concurrent
//! multi-producer stress tests, which are provided in the `#[cfg(test)]`
//! module below.

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicUsize, Ordering};

/// Error returned when [`Sender::send`] finds the channel full.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrySendError {
    /// The channel is currently full; try again later.
    Full,
}

/// Error returned when [`Receiver::recv`] finds the channel empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TryRecvError {
    /// The channel is currently empty; try again later.
    Empty,
}

struct Slot<T> {
    /// Written flag: `0` = empty, `1` = contains a value.
    ready: AtomicUsize,
    value: UnsafeCell<Option<T>>,
}

/// A bounded MPSC channel over `N` slots.
pub struct Channel<T, const N: usize> {
    head: AtomicUsize, // next slot producers write
    tail: AtomicUsize, // next slot consumer reads
    slots: [Slot<T>; N],
}

impl<T, const N: usize> Channel<T, N> {
    #[allow(clippy::declare_interior_mutable_const)]
    const INIT_SLOT: Slot<T> = Slot {
        ready: AtomicUsize::new(0),
        value: UnsafeCell::new(None),
    };

    /// Create a new, empty channel.
    pub const fn new() -> Self {
        Channel {
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            slots: [Self::INIT_SLOT; N],
        }
    }

    fn next(idx: usize) -> usize {
        (idx + 1) % N
    }
}

impl<T, const N: usize> Default for Channel<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

/// The producing end of a [`Channel`].
pub struct Sender<'a, T, const N: usize> {
    channel: &'a Channel<T, N>,
}

impl<'a, T, const N: usize> Sender<'a, T, N> {
    /// Attempt to send `value`. Returns [`TrySendError::Full`] if the ring is
    /// full.
    pub fn send(&self, value: T) -> Result<(), TrySendError> {
        loop {
            let head = self.channel.head.load(Ordering::Relaxed);
            let next_head = Channel::<T, N>::next(head);
            // The ring holds at most `N - 1` items; it is full when the next
            // write position has caught up to the consumer's tail.
            if next_head == self.channel.tail.load(Ordering::Acquire) {
                return Err(TrySendError::Full);
            }
            // Claim the slot by reserving head -> next_head.
            if self
                .channel
                .head
                .compare_exchange(head, next_head, Ordering::AcqRel, Ordering::Relaxed)
                .is_err()
            {
                // A producer raced us; retry from the top.
                continue;
            }
            // Publish the value, then mark ready so the consumer may take it.
            unsafe {
                *self.channel.slots[head].value.get() = Some(value);
            }
            self.channel.slots[head].ready.store(1, Ordering::Release);
            return Ok(());
        }
    }
}

/// The consuming end of a [`Channel`].
pub struct Receiver<'a, T, const N: usize> {
    channel: &'a Channel<T, N>,
}

impl<'a, T, const N: usize> Receiver<'a, T, N> {
    /// Attempt to receive a value. Returns [`TryRecvError::Empty`] if none is
    /// available.
    pub fn recv(&self) -> Result<T, TryRecvError> {
        let tail = self.channel.tail.load(Ordering::Relaxed);
        if self.channel.slots[tail].ready.load(Ordering::Acquire) != 1 {
            return Err(TryRecvError::Empty);
        }
        // Take the value out.
        let value = unsafe { (*self.channel.slots[tail].value.get()).take() }
            .expect("ready slot must hold a value");
        self.channel.slots[tail].ready.store(0, Ordering::Release);
        self.channel
            .tail
            .store(Channel::<T, N>::next(tail), Ordering::Release);
        Ok(value)
    }

    /// Whether a value is immediately available.
    pub fn is_empty(&self) -> bool {
        let tail = self.channel.tail.load(Ordering::Relaxed);
        self.channel.slots[tail].ready.load(Ordering::Acquire) != 1
    }
}

/// Split a [`Channel`] into its [`Sender`] and [`Receiver`] halves.
pub fn channel<T, const N: usize>(ch: &Channel<T, N>) -> (Sender<'_, T, N>, Receiver<'_, T, N>) {
    (Sender { channel: ch }, Receiver { channel: ch })
}

unsafe impl<T: Send, const N: usize> Sync for Channel<T, N> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn send_recv() {
        let ch: Channel<i32, 4> = Channel::new();
        let (tx, rx) = channel(&ch);
        assert!(rx.is_empty());
        assert!(tx.send(1).is_ok());
        assert!(tx.send(2).is_ok());
        assert_eq!(rx.recv(), Ok(1));
        assert_eq!(rx.recv(), Ok(2));
        assert_eq!(rx.recv(), Err(TryRecvError::Empty));
    }

    #[test]
    fn full_then_drain() {
        let ch: Channel<i32, 3> = Channel::new(); // capacity 2
        let (tx, rx) = channel(&ch);
        assert!(tx.send(1).is_ok());
        assert!(tx.send(2).is_ok());
        assert_eq!(tx.send(3), Err(TrySendError::Full));
        assert_eq!(rx.recv(), Ok(1));
        assert!(tx.send(3).is_ok());
        assert_eq!(rx.recv(), Ok(2));
        assert_eq!(rx.recv(), Ok(3));
    }
}

#[cfg(test)]
mod proptests {
    extern crate alloc;
    use super::*;
    use proptest::prelude::*;

    proptest! {
        /// Every accepted send is received exactly once, in FIFO order.
        #[test]
        fn fifo(values in proptest::collection::vec(any::<i32>(), 0..16)) {
            let ch: Channel<i32, 4> = Channel::new();
            let (tx, rx) = channel(&ch);
            let mut sent = alloc::vec::Vec::new();
            for &v in &values {
                if tx.send(v).is_ok() {
                    sent.push(v);
                }
            }
            // Drain whatever is in the channel.
            let mut got: alloc::vec::Vec<i32> = alloc::vec::Vec::new();
            while let Ok(v) = rx.recv() {
                got.push(v);
            }
            prop_assert_eq!(got, sent);
        }
    }
}

#[cfg(test)]
mod concurrent_tests {
    // `std` is only available in test builds for this `#![no_std]` crate.
    extern crate std;
    use super::*;
    use std::collections::BTreeSet;
    use std::sync::Arc;
    use std::thread;

    /// Several producer threads race to enqueue disjoint values into a shared
    /// bounded MPSC channel while a single consumer drains. Every value sent
    /// must be received exactly once (no loss, no duplication). This exercises
    /// the lock-free CAS claim path and the slot-reuse publication ordering
    /// under real contention.
    #[test]
    #[cfg(not(miri))]
    fn concurrent_multi_producer_no_loss() {
        const PRODUCERS: u32 = 4;
        const PER: u32 = 400;
        let ch = Arc::new(Channel::<u32, 16>::new());

        let mut handles = std::vec::Vec::new();
        for p in 0..PRODUCERS {
            let ch = Arc::clone(&ch);
            handles.push(thread::spawn(move || {
                let tx = Sender {
                    channel: ch.as_ref(),
                };
                for i in 0..PER {
                    let v = p * PER + i;
                    // Busy-wait on a full ring; yield to avoid pinning a core.
                    loop {
                        if tx.send(v).is_ok() {
                            break;
                        }
                        thread::yield_now();
                    }
                }
            }));
        }

        let consumer = {
            let ch = Arc::clone(&ch);
            thread::spawn(move || {
                let rx = Receiver {
                    channel: ch.as_ref(),
                };
                let mut seen = BTreeSet::new();
                let total = (PRODUCERS * PER) as usize;
                while seen.len() < total {
                    if let Ok(v) = rx.recv() {
                        assert!(seen.insert(v), "duplicate value {v} received");
                    } else {
                        thread::yield_now();
                    }
                }
                seen
            })
        };

        for h in handles {
            h.join().unwrap();
        }
        let seen = consumer.join().unwrap();
        assert_eq!(seen.len(), (PRODUCERS * PER) as usize);
    }

    /// A small, miri-friendly variant: two producers, few items. Miri's
    /// single-threaded interleaving simulator still finishes in reasonable time
    /// while exercising shared-slot publication across threads.
    #[test]
    #[cfg(miri)]
    fn concurrent_multi_producer_no_loss() {
        const PRODUCERS: u32 = 2;
        const PER: u32 = 10;
        let ch = Arc::new(Channel::<u32, 16>::new());

        let mut handles = std::vec::Vec::new();
        for p in 0..PRODUCERS {
            let ch = Arc::clone(&ch);
            handles.push(thread::spawn(move || {
                let tx = Sender {
                    channel: ch.as_ref(),
                };
                for i in 0..PER {
                    let v = p * PER + i;
                    loop {
                        if tx.send(v).is_ok() {
                            break;
                        }
                    }
                }
            }));
        }

        let consumer = {
            let ch = Arc::clone(&ch);
            thread::spawn(move || {
                let rx = Receiver {
                    channel: ch.as_ref(),
                };
                let mut seen = BTreeSet::new();
                let total = (PRODUCERS * PER) as usize;
                while seen.len() < total {
                    if let Ok(v) = rx.recv() {
                        assert!(seen.insert(v), "duplicate value {v} received");
                    }
                }
                seen
            })
        };

        for h in handles {
            h.join().unwrap();
        }
        let seen = consumer.join().unwrap();
        assert_eq!(seen.len(), (PRODUCERS * PER) as usize);
    }
}
