use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

static X: AtomicBool = AtomicBool::new(false);
static Y: AtomicBool = AtomicBool::new(false);

// Determine before running whether r2 can ever be true? and under what circumstances?
// Then run.
fn main() {
    let t1 = thread::spawn(|| {
        // ① Read Y
        let r1 = Y.load(Ordering::Relaxed);
        // ② Write that value into X
        X.store(r1, Ordering::Relaxed);
    });

    let t2 = thread::spawn(|| {
        // ③ Read X
        let r2 = X.load(Ordering::Relaxed);
        // ④ Write true into Y
        Y.store(true, Ordering::Relaxed);

        println!("r2 = {}", r2);
    });

    t1.join().unwrap();
    t2.join().unwrap();
}

#[cfg(test)]
mod tests {
    use loom::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use loom::sync::Arc;
    use loom::thread;

    #[test]
    fn relaxed_allows_stale_read() {
        loom::model(|| {
            let data = Arc::new(AtomicUsize::new(0));
            let ready = Arc::new(AtomicBool::new(false));

            // Writer
            {
                let data = data.clone();
                let ready = ready.clone();
                thread::spawn(move || {
                    data.store(1, Ordering::Relaxed);
                    ready.store(true, Ordering::Relaxed); // <- change to Release to fix
                });
            }

            // Reader
            {
                let data = data.clone();
                let ready = ready.clone();
                thread::spawn(move || {
                    if ready.load(Ordering::Relaxed) { // <- change to Acquire to fix
                        let value = data.load(Ordering::Relaxed);// <- change to Release to fix
                        // THIS MUST NEVER HAPPEN with Acquire/Release
                        assert_eq!(value, 1);
                    }
                });
            }
        });
    }
}