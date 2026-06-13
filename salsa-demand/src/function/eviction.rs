//! Pluggable cache eviction strategies for memoized function values.
//!
//! This module provides the [`EvictionPolicy`] trait that allows different
//! eviction strategies to be used for salsa tracked functions.

mod lru;
mod noop;

pub use lru::Lru;
pub use noop::NoopEviction;

use crate::Id;

/// Trait for cache eviction strategies.
///
/// Implementations control when memoized values are evicted from the cache.
/// The eviction policy is selected at compile time via the `Configuration` trait.
pub trait EvictionPolicy: Send + Sync {
    /// Create a new eviction policy with the given capacity.
    fn new(capacity: usize) -> Self;

    /// Record that an item was accessed.
    fn record_use(&self, id: Id);

    /// Set the maximum capacity.
    fn set_capacity(&mut self, capacity: usize);

    /// Iterate over items that should be evicted.
    ///
    /// Called once per revision during `reset_for_new_revision`.
    /// The callback `cb` should be invoked for each item to evict.
    fn for_each_evicted(&mut self, cb: impl FnMut(Id));

    /// kvant DEMAND-EVICTOR (additive, not upstream): request that the memo
    /// VALUE for `id` be evicted at the next revision boundary, regardless of
    /// capacity. The default is a no-op so the stock [`Lru`] / [`NoopEviction`]
    /// policies are unaffected. A demand policy overrides this to enqueue `id`
    /// into a shared dead-set that its own [`Self::for_each_evicted`] drains
    /// through salsa's existing value-only eviction path — same call the LRU
    /// uses, so the memo's dependency node + backdate metadata are retained.
    ///
    /// Takes `&self` (like [`Self::record_use`]) so it is reachable on the
    /// shared `&IngredientImpl` returned by the generated `fn_ingredient(db)`
    /// accessor — no `&mut self`, no new `unsafe`.
    #[inline]
    fn enqueue(&self, id: Id) {
        let _ = id;
    }
}

/// Marker trait for eviction policies that have a configurable capacity.
///
/// This trait is used to conditionally generate the `set_lru_capacity` method
/// on tracked functions. Only policies that implement this trait will expose
/// runtime capacity configuration.
pub trait HasCapacity: EvictionPolicy {}
