# Real-time queues

Wait-free structures between one real-time thread and one other thread. After `new`, nothing here allocates, locks or waits, and nothing needs `std.Unsafe`.

| Type | Use |
|---|---|
| `Spsc` | A queue of messages of four words. One thread pushes, one pops. `push` returns `false` when it is full. |
| `SampleRing` | A ring of `f32` samples. `write` takes what fits, and `free` says how much that is. The reader asks with `ready` and drops samples with `skip`. |
| `Latest` | The newest snapshot of eight words, for meters. The reader never sees a mix of two snapshots. |
| `LatestBlock` | The same for snapshots of a size you choose, for the state of the engine. |

Capacities are powers of two. More than one reader or writer at a time breaks a queue, and nothing checks for it.

The slots are `Vec<Atomic<u64>>`, so a relaxed load or store is one plain instruction. The functions that move an index have `@overflow(wrap)`, because the indexes are meant to wrap.

The tests move two million messages and a million snapshots between two threads.
