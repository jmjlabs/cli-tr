# cli-tr

A Rust implementation of the Unix `tr` stream filter supporting character translation, ranges (`a-z`), POSIX classes (`[:lower:]`, `[:upper:]`, `[:digit:]`, `[:space:]`), deletion (`-d`), and repeat squeezing (`-s`).

---

## Architecture

```text
  SET1 / SET2 --> [ expand_set() ] --> POSIX classes, ranges (a-z), escapes (\n, \t)
                         |
                         v
                 [ build_mode() ] --> TrMode::{Translate | Delete | SqueezeOnly}
                         |
  stdin ---------> [ tr_stream() ] --> O(1) HashMap/HashSet lookup + prev_emitted state -> stdout
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Set expansion parser, `TrMode` state machine builder, and stream processor. |
| `src/main.rs` | `clap` CLI wiring over stdin and stdout with `BrokenPipe` handling. |
| `tests/cli.rs` | End-to-end piped stdin tests for range translation and squeezing. |

---

## Design Decisions & Trade-Offs

- **POSIX Truncation/Extension Semantics:** When `SET2` is shorter than `SET1`, remaining characters in `SET1` map to the final character of `SET2`, matching standard Unix `tr`.
- **Explicit Mode Enum (`TrMode`):** Separating `Translate`, `Delete`, and `SqueezeOnly` at startup eliminates repeated boolean branching inside the hot character loop.
- **POSIX Class Expansion:** Supports `[:lower:]`, `[:upper:]`, `[:digit:]`, `[:alpha:]`, `[:alnum:]`, `[:space:]`, `[:blank:]`, and `[:punct:]` without external regex crates.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Time Complexity | `O(N)` | `O(1)` amortized lookup per character. |
| Space Complexity | `O(\|SET1\| + \|SET2\|)` | Pre-compiled character lookup tables. |

---

## Usage & Testing

```bash
cargo build --release
echo "hello world" | ./target/release/cli-tr '[:lower:]' '[:upper:]'
echo "a1b2c3" | ./target/release/cli-tr -d '[:digit:]'
echo "too   many   spaces" | ./target/release/cli-tr -s ' '

make test && make lint
```

---

## Key Engineering Learnings

- **Pre-Compiling Lookup Tables Pays Off:** Expanding ranges and POSIX classes once into `HashMap`/`HashSet` structures keeps the inner loop clean and fast.
- **State Order Matters for `-ds`:** Deleting `SET1` characters before evaluating squeeze continuity on `SET2` ensures newly adjacent characters collapse accurately.
