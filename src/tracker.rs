use std::{
    borrow::{Borrow, BorrowMut},
    fmt::Display,
    hash::Hash,
    ops::{Deref, DerefMut},
};

/// A wrapper that tracks mutable accesses to an inner value.
///
/// The access status is set whenever the tracked value is mutably accessed.
/// It can also be manually set or reset.
///
/// Note that the tracker detects mutable accesses, not actual modifications
/// to the tracked value (except for [`Tracker::checked_set`]).
#[derive(Debug, Default)]
pub struct Tracker<T> {
    inner: T,
    accessed: bool,
}
impl<T> Tracker<T> {
    /// Creates a new tracker for a value.
    ///
    /// [`Tracker::was_accessed`] will return `false` until the tracked value is
    /// mutably accessed or [`Tracker::set_accessed`] is called.
    ///
    /// If the tracker should be marked as accessed immediately, consider using
    /// [`Tracker::new_accessed`] instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let tracker = Tracker::new(10);
    /// assert!(!tracker.was_accessed())
    /// ```
    #[inline]
    #[must_use]
    pub const fn new(value: T) -> Self {
        Self {
            inner: value,
            accessed: false,
        }
    }

    /// Creates a new tracker for a value, initially marked as accessed.
    ///
    /// [`Tracker::was_accessed`] will immediately return `true`.
    ///
    /// If the tracker should not initially be marked as accessed, consider using
    /// [`Tracker::new`] instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let tracker = Tracker::new_accessed(10);
    /// assert!(tracker.was_accessed())
    /// ```
    #[inline]
    #[must_use]
    pub const fn new_accessed(value: T) -> Self {
        Self {
            inner: value,
            accessed: true,
        }
    }

    /// Marks the tracker as accessed.
    ///
    /// Since mutable access automatically marks the tracker as accessed, this method is intended
    /// for manually setting the access status.
    ///
    /// This does not modify the tracked value.
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let mut tracker = Tracker::new(10);
    /// tracker.set_accessed();
    /// assert!(tracker.was_accessed());
    /// ```
    #[inline]
    pub const fn set_accessed(&mut self) {
        self.accessed = true;
    }

    /// Returns whether the tracked value has been mutably accessed.
    ///
    /// Unlike [`Tracker::take_accessed`], this method does not reset the access status.
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let mut tracker = Tracker::new(10);
    /// let _mut_ref = tracker.get_mut();
    /// assert!(tracker.was_accessed());
    /// ```
    #[inline]
    #[must_use]
    pub const fn was_accessed(&self) -> bool {
        self.accessed
    }

    /// Returns whether the tracked value has been mutably accessed and resets the access status.
    ///
    /// This is equivalent to calling [`Tracker::was_accessed`] followed by [`Tracker::reset`].
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let mut tracker = Tracker::new(10);
    /// let _mut_ref = tracker.get_mut();
    /// assert!(tracker.take_accessed()); // resets the access status
    /// assert!(!tracker.was_accessed());
    /// ```
    #[inline]
    #[must_use]
    pub const fn take_accessed(&mut self) -> bool {
        let modified = self.accessed;
        self.reset();
        modified
    }

    /// Returns a reference to the tracked value.
    ///
    /// The access status is left untouched.
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let tracker = Tracker::new(10);
    /// let _ref = tracker.get();
    /// assert!(!tracker.was_accessed());
    /// ```
    #[inline]
    #[must_use]
    pub const fn get(&self) -> &T {
        &self.inner
    }

    /// Returns a mutable reference to the tracked value.
    ///
    /// The access status is set to `true` when this method is called, regardless of whether
    /// the value is actually modified.
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let mut tracker = Tracker::new(10);
    /// let _mut_ref = tracker.get_mut();
    /// assert!(tracker.was_accessed());
    /// ```
    #[inline]
    #[must_use]
    pub const fn get_mut(&mut self) -> &mut T {
        self.set_accessed();
        &mut self.inner
    }

    /// Resets the access status to `false`.
    ///
    /// This does not modify the tracked value.
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let mut tracker = Tracker::new(10);
    /// let _mut_ref = tracker.get_mut();
    /// tracker.reset();
    /// assert!(!tracker.was_accessed());
    /// ```
    #[inline]
    pub const fn reset(&mut self) {
        self.accessed = false;
    }

    /// Replaces the tracked value.
    ///
    /// The access status is set to `true` when this method is called, regardless of whether
    /// the value is actually modified.
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let mut tracker = Tracker::new(10);
    /// tracker.set(20);
    /// assert!(tracker.was_accessed());
    /// ```
    #[inline]
    pub fn set(&mut self, value: T) {
        self.inner = value;
        self.set_accessed();
    }

    /// Consumes the tracker and returns the tracked value.
    ///
    /// The access status is discarded.
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let tracker = Tracker::new(10);
    /// let inner = tracker.into_inner();
    /// assert_eq!(inner, 10);
    /// ```
    #[inline]
    #[must_use]
    pub fn into_inner(self) -> T {
        self.inner
    }

    /// Consumes the tracker and returns the tracked value along with its access status.
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let mut tracker = Tracker::new(10);
    /// tracker.set(20);
    /// let (inner, accessed) = tracker.into_parts();
    /// assert_eq!(inner, 20);
    /// assert!(accessed);
    /// ```
    #[inline]
    #[must_use]
    pub fn into_parts(self) -> (T, bool) {
        (self.inner, self.accessed)
    }
}

impl<T: PartialEq> Tracker<T> {
    /// Replaces the tracked value only if it differs from the current value.
    ///
    /// Returns `true` if the value was changed, `false` otherwise.
    ///
    /// The access status is set to `true` only if the value changes.
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let mut tracker = Tracker::new(10);
    /// tracker.checked_set(10);
    /// assert!(!tracker.was_accessed());
    /// tracker.checked_set(20);
    /// assert!(tracker.was_accessed());
    /// ```
    #[inline]
    pub fn checked_set(&mut self, value: T) -> bool {
        if value == self.inner {
            return false;
        }
        self.inner = value;
        self.set_accessed();
        true
    }
}

/// Provides immutable access to the tracked value.
///
/// Immutable access does not affect the access status.
impl<T> Deref for Tracker<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

/// Provides mutable access to the tracked value.
///
/// Mutable access automatically marks the tracker as accessed.
impl<T> DerefMut for Tracker<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.get_mut()
    }
}

impl<T> Borrow<T> for Tracker<T> {
    fn borrow(&self) -> &T {
        &self.inner
    }
}

impl<T> BorrowMut<T> for Tracker<T> {
    fn borrow_mut(&mut self) -> &mut T {
        self.get_mut()
    }
}

impl<T> AsRef<T> for Tracker<T> {
    fn as_ref(&self) -> &T {
        &self.inner
    }
}

impl<T> AsMut<T> for Tracker<T> {
    fn as_mut(&mut self) -> &mut T {
        self.get_mut()
    }
}

/// Compares trackers based on their inner values.
///
/// The access status is ignored during comparison.
impl<T: PartialEq> PartialEq for Tracker<T> {
    fn eq(&self, other: &Self) -> bool {
        self.inner.eq(&other.inner)
    }
}

/// Compares trackers' inner value to an other value of the same type.
impl<T: PartialEq> PartialEq<T> for Tracker<T> {
    fn eq(&self, other: &T) -> bool {
        self.inner.eq(other)
    }
}

/// Compares trackers based on their inner values.
///
/// The access status is ignored during comparison.
impl<T: Eq> Eq for Tracker<T> {}

/// Compares trackers based on their inner values.
///
/// The access status is ignored during comparison.
impl<T: PartialOrd> PartialOrd for Tracker<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.inner.partial_cmp(&other.inner)
    }
}

/// Compares trackers' inner value to an other value of the same type.
impl<T: PartialOrd> PartialOrd<T> for Tracker<T> {
    fn partial_cmp(&self, other: &T) -> Option<std::cmp::Ordering> {
        self.inner.partial_cmp(other)
    }
}

/// Compares trackers based on their inner values.
///
/// The access status is ignored during comparison.
impl<T: Ord> Ord for Tracker<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.inner.cmp(&other.inner)
    }
}

/// Hashes the inner value.
///
/// The access status is ignored.
impl<T: Hash> Hash for Tracker<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.inner.hash(state);
    }
}

/// Formats the inner value using its [`Display`] implementation.
impl<T: Display> Display for Tracker<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.inner.fmt(f)
    }
}

/// Clones the tracked value into a new tracker.
///
/// The cloned tracker is initially marked as not accessed, regardless of the
/// original tracker's access status.
impl<T: Clone> Clone for Tracker<T> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
            accessed: false,
        }
    }
}

impl<T> From<T> for Tracker<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}
