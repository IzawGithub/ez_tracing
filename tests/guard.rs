use core::time::Duration;
use std::thread;

use ez_tracing::{
    console::{Console, Verbosity},
    tracer::Tracer,
    tracing,
};

#[test]
#[should_panic(expected = "Message is flushed with unwinding.")]
fn guard() {
    let _guard = Tracer {
        console: Console {
            verbosity: Verbosity::Info,
        },
        ..Default::default()
    }
    .try_setup_tracer()
    .unwrap();

    thread::spawn(|| {
        tracing::info!("Message is flushed.");
    });

    // Be careful!
    // Even if the guard make sure unwinding takes place and that messages are
    // flushed, the guard has no way to wait for all **other** thread to finish.
    //
    // The main thread is special, in that returning from it, including by
    // unwinding, will exit the OS process directly, killing all other child thread.
    //
    // This result in a *race condition*.
    // Keep in mind that race condition are NOT the same from data race, which safe
    // Rust prevent.
    // You can read more about this [here](https://doc.rust-lang.org/nomicon/races.html).
    //
    // If you want to make sure that all log in a thread appear correctly, you need
    // to implement cooperative cancelation.
    // This is pretty easy to do if you're using (async)[https://tokio.rs/tokio/topics/shutdown]
    thread::spawn(|| {
        thread::sleep(Duration::from_secs(5));
        tracing::info!("Will not be logged.");
    });

    thread::sleep(Duration::from_millis(10));
    panic!("Message is flushed with unwinding.");
}
