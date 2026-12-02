//! # mut-tracker
//!
//! A lightweight wrapper that tracks mutable accesses to an inner value.
//!
//! [`Tracker<T>`] provides transparent access to an inner value while keeping track of whether it has been mutably accessed.
//!
//! The access status is automatically set whenever mutable access is requested, regardless of whether the value is actually modified.
//!
//! The tracker also provides methods to manually manage its access status and to conditionally update the tracked value.
//!
//! ## Features
//!
//! - **Automatic access tracking:** Mutable access through [`Tracker::get_mut`], `DerefMut`, `BorrowMut` or `AsMut` marks the tracker as accessed.
//! - **Explicit status management:** Manually set, get or reset the access status.
//! - **Transparent wrapper:** Supports common traits such as `Deref`, `Borrow`, `AsRef`, `Display`, `Clone` and comparison traits.
//!
//! ## Examples
//!
//! ```
//! use mut_tracker::Tracker;
//!
//! fn main() {
//!     let mut tracker = Tracker::new(10);
//!
//!     // Initially, the value has not been accessed.
//!     assert!(!tracker.was_accessed());
//!
//!     // Immutable access does not affect the status.
//!     let _ref = tracker.get();
//!     assert!(!tracker.was_accessed());
//!
//!     // Mutable access marks the tracker as accessed.
//!     let _mut_ref = tracker.get_mut();
//!     assert!(tracker.was_accessed());
//!
//!     // Retrieve and reset the access status.
//!     assert!(tracker.take_accessed());
//!     assert!(!tracker.was_accessed());
//!
//!     // Update the tracked value.
//!     tracker.set(20);
//!     assert!(tracker.was_accessed());
//!     assert_eq!(*tracker.get(), 20);
//!
//!     // Conditional update.
//!     tracker.reset();
//!     assert!(!tracker.checked_set(20));
//!     assert!(!tracker.was_accessed());
//!     assert_eq!(*tracker.get(), 20);
//!
//!     assert!(tracker.checked_set(30));
//!     assert!(tracker.was_accessed());
//!     assert_eq!(*tracker.get(), 30);
//! }
//! ```
//!
//! [`Tracker<T>`] also works with
//! [deref coercion](https://doc.rust-lang.org/std/ops/trait.Deref.html#deref-coercion):
//!
//! ```rust
//! use mut_tracker::Tracker;
//!
//! fn read(input: &[u8]) {
//!     // immutable access to tracked value
//! }
//!
//! fn write(input: &mut Vec<u8>) {
//!     // mutable access to tracked value
//! }
//!
//! fn main() {
//!     let mut tracker = Tracker::new(vec![1, 2, 3]);
//!
//!     // immutable deref coercion
//!     read(&tracker);
//!     assert!(!tracker.was_accessed());
//!
//!     // mutable deref coercion
//!     write(&mut tracker);
//!     assert!(tracker.was_accessed());
//! }
//! ```
//!
//! ## Important
//!
//! [`Tracker<T>`] tracks mutable accesses, not actual modifications.
//!
//! For example, obtaining a mutable reference marks the tracker as accessed even if the inner value remains unchanged.
//!
//! The exception is [`Tracker::checked_set`], which only marks the tracker as accessed when the new value differs from the current value.

mod tracker;

pub use tracker::Tracker;
