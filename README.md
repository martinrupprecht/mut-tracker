# mut-tracker

[![Crates.io](https://img.shields.io/crates/v/mut-tracker)](https://crates.io/crates/mut-tracker)
[![Documentation](https://docs.rs/mut-tracker/badge.svg)](https://docs.rs/mut-tracker/)
[![License](https://img.shields.io/crates/l/mut-tracker)](LICENSE)

A lightweight wrapper that tracks mutable accesses to an inner value.

`Tracker<T>` provides transparent access to an inner value while keeping track of whether it has been mutably accessed.

The access status is automatically set whenever mutable access is requested, regardless of whether the value is actually modified.

The tracker also provides methods to manually manage its access status and to conditionally update the tracked value.

## Installation

Run the following cargo command in your project directory:

```bash
cargo add mut-tracker
```

Or add the following line to your Cargo.toml:

```toml
mut-tracker = "0.1.0"
```

## Features

- **Automatic access tracking:** Mutable access through `Tracker::get_mut`, `DerefMut`, `BorrowMut` or `AsMut` marks the tracker as accessed.
- **Explicit status management:** Manually set, get or reset the access status.
- **Transparent wrapper:** Supports common traits such as `Deref`, `Borrow`, `AsRef`, `Display`, `Clone` and comparison traits.

## Important

`Tracker<T>` tracks mutable accesses, not actual modifications.

For example, obtaining a mutable reference marks the tracker as accessed even if the inner value remains unchanged.

The exception is `Tracker::checked_set`, which only marks the tracker as accessed when the new value differs from the current value.

## Examples

```rust
use mut_tracker::Tracker;

fn main() {
    let mut tracker = Tracker::new(10);

    // Initially, the value has not been accessed.
    assert!(!tracker.get_accessed());

    // Immutable access does not affect the status.
    let inner_ref = tracker.get();
    assert_eq!(*inner_ref, 10);
    let inner_clone = tracker.get_cloned();
    assert_eq!(inner_clone, 10);
    let inner_copy = tracker.get_copied();
    assert_eq!(inner_copy, 10);
    assert!(!tracker.get_accessed());

    // Easy comparison
    assert_eq!(tracker, 10);
    assert!(tracker > 5);

    // Mutable access marks the tracker as accessed.
    tracker.set(20);
    *tracker.get_mut() += 10;
    assert!(tracker.get_accessed());
    assert_eq!(*tracker.get(), 30);

    // Reset access status
    tracker.reset_accessed();
    assert!(!tracker.get_accessed());

    // Conditional update.
    assert!(!tracker.checked_set(30));
    assert!(!tracker.get_accessed());
    assert!(tracker.checked_set(40));
    assert!(tracker.get_accessed());

    // Easy access check
    if let Some(inner) = tracker.get_if_accessed() {
        assert_eq!(*inner, 40);
    }

    // Retrieve tracked value
    let inner = tracker.into_inner();
    assert_eq!(inner, 40);
}                                                   
```

`Tracker<T>` also works with [deref coercion](https://doc.rust-lang.org/std/ops/trait.Deref.html#deref-coercion):

```rust
use mut_tracker::Tracker;

fn read(input: &[u8]) {
    // immutable access to tracked value
}

fn write(input: &mut Vec<u8>) {
    // mutable access to tracked value
}

fn main() {
    let mut tracker = Tracker::new(vec![1, 2, 3]);

    // immutable deref coercion
    read(&tracker);
    assert!(!tracker.get_accessed());

    // mutable deref coercion
    write(&mut tracker);
    assert!(tracker.get_accessed());
}
```
