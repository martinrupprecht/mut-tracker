use std::{
    sync::{
        LazyLock, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use mut_tracker::Tracker;

static STATUS: LazyLock<Mutex<Tracker<bool>>> = LazyLock::new(Mutex::default);
static STOP_SIGNAL: LazyLock<AtomicBool> = LazyLock::new(AtomicBool::default);

fn check_stop_signal() -> bool {
    STOP_SIGNAL.load(Ordering::Relaxed)
}

fn send_stop_signal() {
    STOP_SIGNAL.store(true, Ordering::Relaxed);
}

fn update_status(number: usize) {
    // flip status if number is multiple of 5
    if number.is_multiple_of(5) {
        let mut status = STATUS.lock().unwrap();
        *status.get_mut() = !status.get_copied();
    }
}

fn print_status_if_accessed() {
    if let Some(status) = STATUS.lock().unwrap().get_if_accessed() {
        println!("Current status: {status}");
    }
}

fn main() {
    thread::scope(|scope| {
        let generator_handle = scope.spawn(|| {
            for n in 0..=50 {
                println!("Current number: {n}");
                update_status(n);
                thread::sleep(Duration::from_millis(100));
            }
        });

        let print_handle = scope.spawn(|| {
            while !check_stop_signal() {
                print_status_if_accessed();
                thread::sleep(Duration::from_millis(100));
            }
        });

        generator_handle.join().unwrap();
        send_stop_signal();
        print_handle.join().unwrap();
    });
}
