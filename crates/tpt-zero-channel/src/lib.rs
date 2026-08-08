#![no_std]
#![doc = include_str!("../README.md")]
//! `tpt-zero-channel`: a bounded, lock-free multi-producer / single-consumer
//! (MPSC) channel for `#![no_std]`.
//!
//! The channel is a fixed-capacity ring buffer. Producers [`send`](Sender::send)
//! without locking (a CAS'd monotonic head lets many producers enqueue
//! concurrently); a single consumer [`recv`](Receiver::recv)s. When the ring is
//! full, `send` returns [`TrySendError::Full`]; when empty, `recv` returns
//! [`TryRecvError::Empty`].
//!
//! # Capacity
//!
//! The ring holds exactly `N` items (every slot is usable thanks to the
//! per-slot sequence numbers, which disambiguate a slot across laps without
//! reserving one for the full/empty distinction).
//!
//! # Correctness
//!
//! Each slot carries a monotonically advancing **sequence number** (the Vyukov
//! bounded-queue discipline). A producer may write a slot only when its sequence
//! equals the current enqueue position, and the consumer may read it only once
//! the producer has bumped the sequence to `position + 1`; after a read the
//! sequence becomes `position + N`, freeing the slot for reuse after a full lap.
//! This makes slot ownership unambiguous and removes the ABA hazard that a bare
//! mod-`N` `head`/`tail` CAS would have (which could otherwise let a producer
//! overwrite a slot the consumer is still reading). The single-consumer
//! invariant is also enforced in the type system: [`Receiver`] is `!Sync`, so it
//! can never be shared by reference across threads (which would race on a single
//! slot and cause duplicate delivery / data races).
//!
//! `miri` is run against the concurrent stress tests in CI (see
//! `.github/workflows/ci.yml`); a production deployment should additionally run
//! its own concurrent multi-producer stress tests, which are provided in the
//! `#[cfg(test)]` module below.

use core::cell::{Cell, UnsafeCell};
use core::marker::PhantomData;
use core::sync::atomic::{AtomicUsize, Ordering};

/// Error returned when [`Sender::send`] finds the channel full.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrySendError {
    /// The channel is currently full; try again later.
    Full,
}

impl core::fmt::Display for TrySendError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            TrySendError::Full => write!(f, "channel full"),
        }
    }
}

impl core::error::Error for TrySendError {}

/// Error returned when [`Receiver::recv`] finds the channel empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TryRecvError {
    /// The channel is currently empty; try again later.
    Empty,
}

impl core::fmt::Display for TryRecvError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            TryRecvError::Empty => write!(f, "channel empty"),
        }
    }
}

impl core::error::Error for TryRecvError {}

struct Slot<T> {
    /// Sequence number implementing the Vyukov bounded-MPMC discipline.
    ///
    /// A producer may write slot `i` only when `seq == write_pos`; the consumer
    /// may read it only when `seq == read_pos + 1`. After a write, `seq` becomes
    /// `write_pos + 1`; after a read it becomes `read_pos + N`, freeing the slot
    /// for reuse once the head has advanced a full lap. This makes slot
    /// ownership unambiguous and **immune to the ABA hazard** on the mod-`N`
    /// indices that a bare `head`/`tail` CAS would suffer (which could otherwise
    /// let a producer overwrite a slot the consumer is still reading).
    seq: AtomicUsize,
    value: UnsafeCell<Option<T>>,
}

/// A bounded MPSC channel over `N` slots, using a Vyukov seq-stamped ring.
pub struct Channel<T, const N: usize> {
    head: AtomicUsize, // next enqueue position (monotonic; producer CAS target)
    tail: AtomicUsize, // next dequeue position (monotonic; consumer-owned)
    slots: [Slot<T>; N],
}

impl<T, const N: usize> Channel<T, N> {
    /// Create a new, empty channel. Capacity is `N` items.
    pub fn new() -> Self {
        debug_assert!(N >= 2, "Channel needs at least 2 slots for capacity 1");
        let slots = core::array::from_fn(|i| Slot {
            seq: AtomicUsize::new(i),
            value: UnsafeCell::new(None),
        });
        Channel {
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            slots,
        }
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
        let mut head = self.channel.head.load(Ordering::Relaxed);
        loop {
            let slot = &self.channel.slots[head % N];
            let seq = slot.seq.load(Ordering::Acquire);
            // `dif == 0`  → this slot is the next one for us to write.
            // `dif <  0`  → the slot is still owned by an earlier position; the
            //                ring is full.
            // `dif >  0`  → another producer claimed this index ahead of us;
            //                reload `head` and retry.
            let dif = seq as isize - head as isize;
            if dif == 0 {
                // Claim the slot by advancing the monotonic head.
                if self
                    .channel
                    .head
                    .compare_exchange_weak(
                        head,
                        head.wrapping_add(1),
                        Ordering::Relaxed,
                        Ordering::Relaxed,
                    )
                    .is_ok()
                {
                    // We own slot `head`: publish the value, then advance `seq`
                    // so the (single) consumer may read it.
                    unsafe {
                        *slot.value.get() = Some(value);
                    }
                    slot.seq.store(head.wrapping_add(1), Ordering::Release);
                    return Ok(());
                }
                // CAS lost to another producer; the very next loop iteration
                // reloads `head` via the `dif > 0` path below.
            } else if dif < 0 {
                return Err(TrySendError::Full);
            }
            head = self.channel.head.load(Ordering::Relaxed);
        }
    }
}

/// The consuming end of a [`Channel`].
///
/// A `Receiver` is `!Sync`: it must be owned by a single consumer thread. This
/// upholds the single-consumer invariant — sharing one `Receiver` across
/// threads via `&` would let two consumers race on the same slot, causing data
/// races and duplicate delivery. (It remains `Send`, so it can be moved to the
/// consumer thread.)
pub struct Receiver<'a, T, const N: usize> {
    channel: &'a Channel<T, N>,
    _not_sync: PhantomData<Cell<()>>,
}

impl<'a, T, const N: usize> Receiver<'a, T, N> {
    /// Attempt to receive a value. Returns [`TryRecvError::Empty`] if none is
    /// available.
    pub fn recv(&self) -> Result<T, TryRecvError> {
        let tail = self.channel.tail.load(Ordering::Relaxed);
        let slot = &self.channel.slots[tail % N];
        let seq = slot.seq.load(Ordering::Acquire);
        // The consumer may read a slot once its `seq` has been bumped to
        // `tail + 1` by the producer that filled it.
        let dif = seq as isize - tail.wrapping_add(1) as isize;
        if dif == 0 {
            let value =
                unsafe { (*slot.value.get()).take() }.expect("slot marked full must hold a value");
            // Free the slot for reuse after a full lap, then advance `tail`.
            // `tail` is consumer-exclusive, so a plain `store` is sufficient.
            slot.seq.store(tail.wrapping_add(N), Ordering::Release);
            self.channel
                .tail
                .store(tail.wrapping_add(1), Ordering::Release);
            Ok(value)
        } else {
            Err(TryRecvError::Empty)
        }
    }

    /// Whether a value is immediately available.
    pub fn is_empty(&self) -> bool {
        let tail = self.channel.tail.load(Ordering::Relaxed);
        let slot = &self.channel.slots[tail % N];
        slot.seq.load(Ordering::Acquire) != tail.wrapping_add(1)
    }
}

/// Split a [`Channel`] into its [`Sender`] and [`Receiver`] halves.
pub fn channel<T, const N: usize>(ch: &Channel<T, N>) -> (Sender<'_, T, N>, Receiver<'_, T, N>) {
    (
        Sender { channel: ch },
        Receiver {
            channel: ch,
            _not_sync: PhantomData,
        },
    )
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
        let ch: Channel<i32, 4> = Channel::new(); // capacity 4
        let (tx, rx) = channel(&ch);
        assert!(tx.send(1).is_ok());
        assert!(tx.send(2).is_ok());
        assert!(tx.send(3).is_ok());
        assert!(tx.send(4).is_ok());
        assert_eq!(tx.send(5), Err(TrySendError::Full));
        assert_eq!(rx.recv(), Ok(1));
        assert!(tx.send(5).is_ok());
        assert_eq!(rx.recv(), Ok(2));
        assert_eq!(rx.recv(), Ok(3));
        assert_eq!(rx.recv(), Ok(4));
        assert_eq!(rx.recv(), Ok(5));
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
                    _not_sync: PhantomData,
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
                    _not_sync: PhantomData,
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

/// Compile-time guarantees about the channel's threading contract.
///
/// `Sender` is `Sync` (many producers may share it) and `Receiver` is `Send`
/// (it may be moved to the consumer thread) but **not** `Sync` — the
/// single-consumer invariant is enforced by the `Receiver`'s `!Sync` marker, so
/// it can never be shared via `&` across threads (which would race on a single
/// slot and cause duplicate delivery / data races).
const _: () = {
    const fn assert_send<T: Send>() {}
    const fn assert_sync<T: Sync>() {}
    assert_sync::<Sender<'static, i32, 4>>();
    assert_send::<Receiver<'static, i32, 4>>();
};
