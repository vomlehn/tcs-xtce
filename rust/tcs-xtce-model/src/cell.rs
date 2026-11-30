//! The cell that each shared record of the model lives in, which lets a
//! model be built by changing its records in place and then, once built,
//! be read from several threads at once without a lock.
//!
//! A [`Record`] goes through two stages:
//!
//! - While the model is built, it is a `RefCell` that may be shared across
//!   threads: [`Record::get`] borrows it to read and [`Record::get_mut`] to
//!   change, each counted with an atomic, and a borrow that conflicts with
//!   another panics, as `RefCell`'s does.
//! - Once built, the records made while a [`Building`] was open are frozen
//!   ([`Building::freeze`]) and belong to a [`Frozen`]. They can no longer
//!   be changed through `get_mut`. [`Record::read`], given the `Frozen`,
//!   reads one with no atomic operation at all, so that the hot paths of
//!   packing and unpacking take no lock and write no shared memory;
//!   `get` still works too, counted as before.
//!
//! A model's records hold one another in cycles of reference counts. To
//! free them, [`Record::edit`] changes a frozen record, given the `Frozen`
//! mutably: no lock-free reader can be using it then, since each holds the
//! `Frozen` borrowed, and a counted one makes `edit` refuse.

use std::cell::{RefCell, UnsafeCell};
use std::fmt;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Weak};

/// The state bit that says a record is frozen.
const FROZEN: usize = 1 << (usize::BITS - 1);
/// The state bit that says a record is being changed.
const WRITING: usize = 1 << (usize::BITS - 2);
/// The state bits that count a record's counted readers.
const READERS: usize = WRITING - 1;

/// The number the next [`Frozen`] takes; none is 0, which says a record
/// has no owner.
static NEXT_OWNER: AtomicU64 = AtomicU64::new(1);

/// A record of the model: a value that the model shares, changed while
/// the model is built and only read once it is frozen.
pub struct Record<T> {
    /// Whether it is frozen, whether it is being changed, and how many
    /// counted borrows read it.
    state: AtomicUsize,
    /// The number of the [`Frozen`] it belongs to once frozen, or 0.
    owner: AtomicU64,
    /// The value.
    value: UnsafeCell<T>,
}

// SAFETY: a Record hands out `&T` to several threads at once only as a
// `RwLock` does, under the counted state or, once frozen, while the
// `Frozen` that owns it is borrowed shared; and `&mut T` only while no
// other borrow exists. So it may be shared where `RwLock<T>` may: where T
// is Send and Sync. Being Send needs nothing beyond T: Send, which the
// compiler derives from the `UnsafeCell<T>`.
unsafe impl<T: Send + Sync> Sync for Record<T> {}

/// A borrow of a record to read it.
pub struct Ref<'a, T> {
    /// The record.
    record: &'a Record<T>,
    /// Whether the borrow is counted in the record's state, and so is
    /// uncounted when dropped; a lock-free read of a frozen record isn't.
    counted: bool,
}

/// A borrow of a record to change it.
pub struct RefMut<'a, T> {
    /// The record.
    record: &'a Record<T>,
}

/// What owns a model's frozen records: given shared, it reads them with
/// no lock ([`Record::read`]); given mutably, it changes them to free
/// them ([`Record::edit`]). It can't be cloned, so that one borrowed
/// mutably is the only one there is that owns them.
#[derive(Debug)]
pub struct Frozen {
    /// Its number, which the records it owns carry.
    id: u64,
}

/// A record that can be frozen, whatever its type.
trait Freeze {
    /// Freezes the record, if no one has done so already.
    ///
    /// # Arguments
    ///
    /// * `owner` - The number of the [`Frozen`] it is to belong to.
    ///
    /// # Panics
    ///
    /// If it is borrowed.
    fn freeze(&self, owner: u64);
}

thread_local! {
    /// The records made on this thread while a [`Building`] is open, to
    /// be frozen when it closes. Each is held weakly, so that one dropped
    /// while the model is built is freed then. State of the thread alone:
    /// a model is built on one thread.
    static MADE: RefCell<Option<Vec<Weak<dyn Freeze>>>> =
        const { RefCell::new(None) };
}

/// The building of a model on this thread: every record made until it is
/// frozen or dropped is noted, so that [`Building::freeze`] can freeze
/// them all. One opened while another is open sets the other aside until
/// it ends. It is the state of the thread that builds the model, so it is
/// neither Send nor Sync, deliberately: it notes the records made on that
/// thread alone.
pub struct Building {
    /// The records of the Building this one set aside, if any.
    outer: Option<Vec<Weak<dyn Freeze>>>,
    /// Whether it has been frozen, and so given the outer one back.
    done: bool,
}

impl<T> Record<T> {
    /// Gives the value its record, noting it to be frozen if a
    /// [`Building`] is open on this thread.
    ///
    /// # Arguments
    ///
    /// * `value` - The value.
    ///
    /// # Returns
    ///
    /// The one reference to the record so far.
    pub fn new(value: T) -> Arc<Self>
    where
        T: 'static,
    {
        let r = Arc::new(Record {
            state: AtomicUsize::new(0),
            owner: AtomicU64::new(0),
            value: UnsafeCell::new(value),
        });
        MADE.with(|m| {
            if let Some(made) = m.borrow_mut().as_mut() {
                let w: Weak<dyn Freeze> = Arc::downgrade(&r) as _;
                made.push(w);
            }
        });
        r
    }

    /// Borrows the record to read it, counting the borrow.
    ///
    /// # Returns
    ///
    /// A reference to the value, until the guard is dropped.
    ///
    /// # Panics
    ///
    /// If it is being changed.
    pub fn get(&self) -> Ref<'_, T> {
        let mut s = self.state.load(Ordering::Relaxed);
        loop {
            if s & WRITING != 0 {
                panic!("a record read while it is being changed");
            }
            if s & READERS == READERS {
                panic!("a record borrowed too many times at once");
            }
            match self.state.compare_exchange_weak(
                s,
                s + 1,
                Ordering::Acquire,
                Ordering::Relaxed,
            ) {
                Ok(_) => {
                    return Ref {
                        record: self,
                        counted: true,
                    }
                }
                Err(now) => s = now,
            }
        }
    }

    /// Borrows the record to change it, while the model is built.
    ///
    /// # Returns
    ///
    /// A mutable reference to the value, until the guard is dropped.
    ///
    /// # Panics
    ///
    /// If it is borrowed elsewhere, or frozen.
    pub fn get_mut(&self) -> RefMut<'_, T> {
        match self.state.compare_exchange(
            0,
            WRITING,
            Ordering::Acquire,
            Ordering::Relaxed,
        ) {
            Ok(_) => RefMut { record: self },
            Err(s) if s & FROZEN != 0 => {
                panic!("a frozen record changed while not being freed")
            }
            Err(_) => panic!("a record changed while it is borrowed"),
        }
    }

    /// Borrows the record to read it, with no atomic operation if it is
    /// one of those `frozen` owns, and counted, as [`Record::get`] does,
    /// otherwise.
    ///
    /// # Arguments
    ///
    /// * `frozen` - What owns the model's frozen records.
    ///
    /// # Returns
    ///
    /// A reference to the value, until the guard is dropped.
    ///
    /// # Panics
    ///
    /// If it isn't frozen and is being changed.
    #[inline]
    pub fn read<'a>(&'a self, frozen: &'a Frozen) -> Ref<'a, T> {
        // Acquire, to see the value as it was when it was frozen. The
        // owner was stored before the bit was set, and never changes.
        if self.state.load(Ordering::Acquire) & FROZEN != 0
            && self.owner.load(Ordering::Relaxed) == frozen.id
        {
            // SAFETY (for the guard's Deref): the record is frozen and
            // `frozen` owns it. A frozen record is changed only through
            // `edit`, which needs `frozen` mutably, and so can't run while
            // this borrow of it lasts, and doesn't start while a counted
            // borrow lasts.
            Ref {
                record: self,
                counted: false,
            }
        } else {
            self.get()
        }
    }

    /// Borrows a record to change it while its model is freed: a frozen
    /// one that `frozen` owns, or one not frozen.
    ///
    /// # Arguments
    ///
    /// * `frozen` - What owns the model's frozen records.
    ///
    /// # Returns
    ///
    /// A mutable reference to the value, until the guard is dropped; or
    /// `None` if the record is borrowed elsewhere, or frozen and owned by
    /// another.
    pub fn edit<'a>(&'a self, frozen: &'a mut Frozen) -> Option<RefMut<'a, T>> {
        let s = self.state.load(Ordering::Acquire);
        let from = if s & FROZEN != 0 {
            if self.owner.load(Ordering::Relaxed) != frozen.id {
                return None;
            }
            FROZEN
        } else {
            0
        };
        // Counted readers and other writers make the exchange fail; no
        // lock-free reader of a record `frozen` owns can exist while it
        // is borrowed mutably here.
        self.state
            .compare_exchange(
                from,
                from | WRITING,
                Ordering::Acquire,
                Ordering::Relaxed,
            )
            .ok()
            .map(|_| RefMut { record: self })
    }

    /// Gives the record's address, which tells it from every other while
    /// it lives.
    ///
    /// # Returns
    ///
    /// The address.
    pub fn addr(&self) -> usize {
        self as *const Self as *const () as usize
    }
}

impl<T> Freeze for Record<T> {
    fn freeze(&self, owner: u64) {
        match self.state.compare_exchange(
            0,
            WRITING,
            Ordering::Acquire,
            Ordering::Relaxed,
        ) {
            Ok(_) => {
                self.owner.store(owner, Ordering::Relaxed);
                // Release, so that a lock-free reader that sees the bit
                // sees the owner and the value as they are now.
                self.state.store(FROZEN, Ordering::Release);
            }
            Err(s) if s & FROZEN != 0 => {}
            Err(_) => panic!("a record frozen while it is borrowed"),
        }
    }
}

impl<T: fmt::Debug> fmt::Debug for Record<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.state.load(Ordering::Relaxed);
        if s & WRITING != 0 {
            return f.write_str("Record { <being changed> }");
        }
        f.debug_struct("Record")
            .field("value", &*self.get())
            .finish()
    }
}

impl<T> Deref for Ref<'_, T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &T {
        // SAFETY: the guard is a counted borrow, which keeps `get_mut` and
        // `edit` out, or a lock-free one of a frozen record whose owner is
        // borrowed for as long (see `Record::read`).
        unsafe { &*self.record.value.get() }
    }
}

impl<T> Drop for Ref<'_, T> {
    #[inline]
    fn drop(&mut self) {
        if self.counted {
            self.record.state.fetch_sub(1, Ordering::Release);
        }
    }
}

impl<T> Deref for RefMut<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: the guard holds the record's only borrow.
        unsafe { &*self.record.value.get() }
    }
}

impl<T> DerefMut for RefMut<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: the guard holds the record's only borrow.
        unsafe { &mut *self.record.value.get() }
    }
}

impl<T> Drop for RefMut<'_, T> {
    fn drop(&mut self) {
        // Leaves the frozen bit as it was.
        self.record.state.fetch_and(!WRITING, Ordering::Release);
    }
}

impl Building {
    /// Starts noting the records made on this thread.
    ///
    /// # Returns
    ///
    /// The building, which [`Building::freeze`] ends.
    pub fn start() -> Self {
        let outer = MADE.with(|m| m.borrow_mut().replace(Vec::new()));
        Building { outer, done: false }
    }

    /// Freezes every record made on this thread since the building
    /// started that is still alive.
    ///
    /// # Returns
    ///
    /// What owns them now.
    ///
    /// # Panics
    ///
    /// If one of them is borrowed.
    pub fn freeze(mut self) -> Frozen {
        let made = self.end();
        let frozen = Frozen {
            id: NEXT_OWNER.fetch_add(1, Ordering::Relaxed),
        };
        for r in made.iter().filter_map(Weak::upgrade) {
            r.freeze(frozen.id);
        }
        frozen
    }

    /// Stops noting records, giving the outer building its own back.
    ///
    /// # Returns
    ///
    /// The records this one noted.
    fn end(&mut self) -> Vec<Weak<dyn Freeze>> {
        self.done = true;
        let outer = self.outer.take();
        MADE.with(|m| std::mem::replace(&mut *m.borrow_mut(), outer))
            .unwrap_or_default()
    }
}

impl Drop for Building {
    fn drop(&mut self) {
        if !self.done {
            self.end();
        }
    }
}

impl Frozen {
    /// Makes an owner of no records, for reading a model that isn't
    /// frozen, which [`Record::read`] then reads counted. There may be
    /// many: number 0, which they share, is no frozen record's.
    ///
    /// # Returns
    ///
    /// The owner.
    pub const fn none() -> Self {
        Frozen { id: 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks that a type may be sent to and shared between threads.
    fn send_sync<T: Send + Sync>() {}

    #[test]
    fn is_send_sync() {
        send_sync::<Record<String>>();
        send_sync::<Frozen>();
    }

    #[test]
    fn builds_then_reads_frozen() {
        let b = Building::start();
        let r = Record::new(1);
        *r.get_mut() += 1;
        let mut f = b.freeze();
        assert_eq!(*r.read(&f), 2);
        assert_eq!(*r.get(), 2);
        {
            let g = r.read(&f);
            assert!(!g.counted);
        }
        // A counted reader keeps an edit out.
        {
            let g = r.get();
            assert!(r.state.load(Ordering::Relaxed) & READERS == 1);
            drop(g);
        }
        *r.edit(&mut f).unwrap() = 5;
        assert_eq!(*r.read(&f), 5);
        let other = Frozen::none();
        assert!(r.read(&other).counted);
    }

    #[test]
    #[should_panic(expected = "frozen record changed")]
    fn frozen_refuses_get_mut() {
        let b = Building::start();
        let r = Record::new(1);
        let _f = b.freeze();
        *r.get_mut() = 2;
    }

    #[test]
    fn edit_refuses_while_read() {
        let b = Building::start();
        let r = Record::new(1);
        let mut f = b.freeze();
        let other = Frozen::none();
        let g = r.read(&other);
        assert!(r.edit(&mut f).is_none());
        drop(g);
        assert!(r.edit(&mut f).is_some());
    }

    #[test]
    fn records_outside_building_stay_open() {
        let r = Record::new(1);
        let _f = Building::start().freeze();
        *r.get_mut() = 3;
        assert_eq!(*r.get(), 3);
    }
}
