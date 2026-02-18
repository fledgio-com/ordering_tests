# Atomic Ordering Workshop

A hands-on workshop exploring the impact of `Ordering::Relaxed` vs happens-before relationships in Rust.

## What This Demonstrates

### Main Program
The program spawns two threads with atomic operations using `Ordering::Relaxed`:
- Thread 1: Reads Y, writes result to X
- Thread 2: Reads X, writes true to Y

**Question to explore:** Can `r2` ever be `true`? Under what circumstances?

Run the program multiple times to observe the behavior:
```bash
cargo run
```

### Loom Test
The test demonstrates how `Ordering::Relaxed` can allow stale reads in a writer/reader scenario.

Run the test to see all possible interleavings:
```bash
cargo test
```

The test will **fail** with Relaxed ordering, showing that the reader can miss the writer's update.

**Fix:** Change `Ordering::Relaxed` to `Ordering::Release` (writer) and `Ordering::Acquire` (reader) to establish proper happens-before relationships.

## About Loom

[Loom](https://github.com/tokio-rs/loom) is a model checker for concurrent Rust code. It exhaustively explores all possible thread interleavings to find concurrency bugs that might only appear rarely in practice.

## Learning Goals

- Understand why `Ordering::Relaxed` doesn't provide synchronization
- Learn when you need `Acquire`/`Release` ordering
- See how loom can detect concurrency issues that are hard to reproduce
