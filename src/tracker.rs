#[cfg(feature = "std")]
use std::{
    borrow::{Borrow, BorrowMut},
    error::Error,
    fmt::Display,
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
    /// [`Tracker::get_accessed`] will return `false` until the tracked value is
    /// mutably accessed or [`Tracker::mark_accessed`] is called.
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
    ///
    /// // value is not marked as accessed
    /// assert!(!tracker.get_accessed())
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
    /// [`Tracker::get_accessed`] will immediately return `true`.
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
    ///
    /// // value is marked as accessed
    /// assert!(tracker.get_accessed())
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
    ///
    /// tracker.mark_accessed();
    ///
    /// // value is marked as accessed
    /// assert!(tracker.get_accessed());
    /// ```
    #[inline]
    pub const fn mark_accessed(&mut self) {
        self.accessed = true;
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
    ///
    /// // accessing value here
    /// let _mut_ref = tracker.get_mut();
    ///
    /// tracker.reset_accessed();
    ///
    /// // value is not marked as accessed anymore
    /// assert!(!tracker.get_accessed());
    /// ```
    #[inline]
    pub const fn reset_accessed(&mut self) {
        self.accessed = false;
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
    ///
    /// // value accessed here
    /// let _mut_ref = tracker.get_mut();
    ///
    /// // value is marked as accessed
    /// assert!(tracker.get_accessed());
    /// ```
    #[inline]
    #[must_use]
    pub const fn get_accessed(&self) -> bool {
        self.accessed
    }

    /// Returns whether the tracked value has been mutably accessed and resets the access status.
    ///
    /// This is equivalent to calling [`Tracker::get_accessed`] followed by [`Tracker::reset_accessed`].
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let mut tracker = Tracker::new(10);
    ///
    /// // value accessed here
    /// let _mut_ref = tracker.get_mut();
    ///
    /// // value is marked as accessed, resets the access status
    /// assert!(tracker.take_accessed());
    ///
    /// // value is not marked as accessed
    /// assert!(!tracker.get_accessed());
    /// ```
    #[must_use]
    pub const fn take_accessed(&mut self) -> bool {
        let accessed = self.accessed;
        self.reset_accessed();
        accessed
    }

    /// Returns a reference to the tracked value.
    ///
    /// The access status is left untouched.
    ///
    /// To get an owned value, consider using [`Tracker::get_cloned`] or [`Tracker::get_copied`].
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let tracker = Tracker::new(10);
    /// let _ref = tracker.get();
    ///
    /// // value is not marked as accessed
    /// assert!(!tracker.get_accessed());
    /// ```
    #[inline]
    #[must_use]
    pub const fn get(&self) -> &T {
        &self.inner
    }

    /// Returns a reference to the tracked value only if it has been marked as accessed,
    /// returns `None` otherwise.
    ///
    /// The access status is left untouched.
    ///
    /// If the access status should be reset, consider using [`Tracker::take_if_accessed`].
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let mut tracker = Tracker::new(10);
    ///
    /// // value is not marked as accessed
    /// assert!(tracker.get_if_accessed().is_none());
    ///
    /// // accessing value here
    /// tracker.set(20);
    ///
    /// // value is marked as accessed
    /// let take = tracker.get_if_accessed().copied();
    /// assert!(take.is_some());
    /// assert_eq!(take.unwrap(), 20);
    /// ```
    #[must_use]
    pub fn get_if_accessed(&self) -> Option<&T> {
        self.get_accessed().then(|| self.get())
    }

    /// Returns a reference to the tracked value only if it has been marked as accessed,
    /// returns `None` otherwise.
    ///
    /// The access status is reset.
    ///
    /// This is equivalent to calling [`Tracker::get_if_accessed`] followed by [`Tracker::reset_accessed`].
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let mut tracker = Tracker::new(10);
    ///
    /// // value is not marked as accessed
    /// assert!(tracker.take_if_accessed().is_none());
    ///
    /// // accessing value here
    /// tracker.set(20);
    ///
    /// // value is marked as accessed, resets access status
    /// let take = tracker.take_if_accessed().copied();
    /// assert!(take.is_some());
    /// assert_eq!(take.unwrap(), 20);
    ///
    /// // value is not marked as accessed
    /// assert!(!tracker.get_accessed());
    /// ```
    #[must_use]
    pub fn take_if_accessed(&mut self) -> Option<&T> {
        self.take_accessed().then(|| self.get())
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
    ///
    /// // get mutable reference
    /// let _mut_ref = tracker.get_mut();
    ///
    /// // value is marked as accessed
    /// assert!(tracker.get_accessed());
    /// ```
    #[inline]
    #[must_use]
    pub const fn get_mut(&mut self) -> &mut T {
        self.mark_accessed();
        &mut self.inner
    }

    /// Returns a mutable reference to the tracked value only if it has been marked as accessed,
    /// returns `None` otherwise.
    ///
    /// The access status is left untouched since mutable borrow only occurs if the value has
    /// already been accessed.
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let mut tracker = Tracker::new(10);
    ///
    /// // value is not marked as accessed
    /// assert!(tracker.get_mut_if_accessed().is_none());
    ///
    /// // accessing value here
    /// tracker.set(20);
    ///
    /// // value is marked as accessed
    /// let mut take = tracker.get_mut_if_accessed();
    /// assert!(take.is_some());
    ///
    /// let mut_ref = take.unwrap();
    /// assert_eq!(*mut_ref, 20);
    /// *mut_ref += 10;
    /// assert_eq!(*mut_ref, 30);
    /// ```
    #[must_use]
    pub fn get_mut_if_accessed(&mut self) -> Option<&mut T> {
        self.get_accessed().then(|| self.get_mut())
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
    ///
    /// // value is marked as accessed
    /// assert!(tracker.get_accessed());
    /// ```
    #[inline]
    pub fn set(&mut self, value: T) {
        self.inner = value;
        self.mark_accessed();
    }

    /// Consumes the tracker and returns the tracked value.
    ///
    /// The access status is discarded.
    ///
    /// For retrieving both the value and the access status, consider using [`Tracker::into_parts`].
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
    /// If the value is not marked as accessed:
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let mut tracker = Tracker::new(10);
    ///
    /// let (inner, accessed) = tracker.into_parts();
    /// assert_eq!(inner, 10);
    /// assert!(!accessed);
    /// ```
    ///
    /// If the value is marked as accessed:
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let mut tracker = Tracker::new(10);
    ///
    /// // value accessed here
    /// tracker.set(20);
    ///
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
    ///
    /// assert!(!tracker.checked_set(10));
    /// // value is not marked as accessed since the value is still the same
    /// assert!(!tracker.get_accessed());
    ///
    /// assert!(tracker.checked_set(20));
    /// // value is marked as accessed since the value changed
    /// assert!(tracker.get_accessed());
    /// ```
    pub fn checked_set(&mut self, value: T) -> bool {
        if value == self.inner {
            return false;
        }
        self.inner = value;
        self.mark_accessed();
        true
    }
}

impl<T: Clone> Tracker<T> {
    /// Returns the tracked value after being cloned.
    ///
    /// The access status is left untouched.
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let tracker = Tracker::new(10);
    /// let _inner = tracker.get_cloned();
    ///
    /// // value is not marked as accessed
    /// assert!(!tracker.get_accessed());
    /// ```
    #[inline]
    #[must_use]
    pub fn get_cloned(&self) -> T {
        self.inner.clone()
    }
}

impl<T: Copy> Tracker<T> {
    /// Returns the tracked value after being copied.
    ///
    /// The access status is left untouched.
    ///
    /// # Examples
    ///
    /// ```
    /// use mut_tracker::Tracker;
    ///
    /// let tracker = Tracker::new(10);
    /// let _inner = tracker.get_copied();
    ///
    /// // value is not marked as accessed
    /// assert!(!tracker.get_accessed());
    /// ```
    #[inline]
    #[must_use]
    pub fn get_copied(&self) -> T {
        self.inner
    }
}

/// Provides immutable access to the tracked value.
///
/// Immutable access does not affect the access status.
#[cfg(feature = "std")]
impl<T> Deref for Tracker<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

/// Provides mutable access to the tracked value.
///
/// Mutable access automatically marks the tracker as accessed.
#[cfg(feature = "std")]
impl<T> DerefMut for Tracker<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.get_mut()
    }
}

#[cfg(feature = "std")]
impl<T> Borrow<T> for Tracker<T> {
    fn borrow(&self) -> &T {
        &self.inner
    }
}

#[cfg(feature = "std")]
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
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.inner.partial_cmp(&other.inner)
    }
}

/// Compares trackers' inner value to an other value of the same type.
impl<T: PartialOrd> PartialOrd<T> for Tracker<T> {
    fn partial_cmp(&self, other: &T) -> Option<core::cmp::Ordering> {
        self.inner.partial_cmp(other)
    }
}

/// Compares trackers based on their inner values.
///
/// The access status is ignored during comparison.
impl<T: Ord> Ord for Tracker<T> {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.inner.cmp(&other.inner)
    }
}

/// Formats the inner value using its [`Display`] implementation.
#[cfg(feature = "std")]
impl<T: Display> Display for Tracker<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.inner.fmt(f)
    }
}

#[cfg(feature = "std")]
impl<T: Error> Error for Tracker<T> {}

impl<T> From<T> for Tracker<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

#[cfg(feature = "serde")]
impl<T: serde::Serialize> serde::Serialize for Tracker<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.inner.serialize(serializer)
    }
}

/// Deserializes the tracked value into a new tracker.
///
/// The deserialized tracker is not initially marked as accessed.
#[cfg(feature = "serde")]
impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for Tracker<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(Self {
            inner: T::deserialize(deserializer)?,
            accessed: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::Tracker;

    #[cfg(feature = "std")]
    use std::borrow::{Borrow, BorrowMut};

    fn read(_input: &[u8]) {}

    #[cfg(feature = "std")]
    fn push_one(input: &mut Vec<u8>) {
        input.push(1);
    }

    #[test]
    #[cfg(feature = "std")]
    fn deref() {
        let mut tracker = Tracker::new(vec![1, 2, 3]);

        read(&tracker);
        assert!(!tracker.get_accessed());

        push_one(&mut tracker);
        assert!(tracker.get_accessed());
        assert_eq!(tracker.get().len(), 4);
    }

    #[test]
    #[cfg(feature = "std")]
    fn borrow() {
        let mut tracker = Tracker::new(10);

        let _ref: &u8 = tracker.borrow();
        assert!(!tracker.get_accessed());

        let ref_mut: &mut u8 = tracker.borrow_mut();
        *ref_mut += 1;
        assert!(tracker.get_accessed());
        assert_eq!(tracker.get_copied(), 11);
    }

    #[test]
    fn as_ref() {
        let mut tracker = Tracker::new(10);

        let _ref: &u8 = tracker.as_ref();
        assert!(!tracker.get_accessed());

        let ref_mut: &mut u8 = tracker.as_mut();
        *ref_mut += 1;
        assert!(tracker.get_accessed());
        assert_eq!(tracker.get_copied(), 11);
    }

    #[test]
    fn comparison() {
        let tracker = Tracker::new(10);
        assert_eq!(tracker, 10);
        assert!(tracker > 5);
        assert!(tracker < 15);
    }

    #[test]
    fn from() {
        let tracker = Tracker::from(10);
        assert_eq!(tracker.get_copied(), 10);
        assert!(!tracker.get_accessed());
    }
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use super::*;
    use serde::{Deserialize, Serialize};
    use serde_json::json;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct TestData {
        name: String,
        value: i32,
    }

    #[test]
    fn serialize() {
        let tracker = Tracker::new(10);
        let serialized = serde_json::to_string(&tracker).unwrap();
        assert_eq!(serialized, "10");
    }

    #[test]
    fn deserialize() {
        let serialized = "10";
        let tracker = serde_json::from_str::<Tracker<u8>>(serialized).unwrap();
        assert_eq!(tracker.get_copied(), 10);
        assert!(!tracker.get_accessed());
    }

    #[test]
    fn serialize_custom_type() {
        let data = TestData {
            name: "test".into(),
            value: 10,
        };
        let tracker = Tracker::new(data);
        let serialized = serde_json::to_value(&tracker).unwrap();
        assert_eq!(serialized, json!({"name": "test", "value": 10}));
    }

    #[test]
    fn deserialize_custom_type() {
        let serialized = json!({"name": "test", "value": 10});
        let tracker = serde_json::from_value::<Tracker<TestData>>(serialized).unwrap();
        assert!(!tracker.get_accessed());
        assert_eq!(
            tracker.into_inner(),
            TestData {
                name: "test".into(),
                value: 10
            }
        )
    }
}
