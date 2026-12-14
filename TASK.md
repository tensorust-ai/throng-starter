# Task for the swarm

`slugify` breaks on real titles: `slugify("  Rust:  Fast, Safe & Fun! ")` returns
`"--rust:--fast,-safe-&-fun!-"`. It should return `"rust-fast-safe-fun"`:
drop punctuation, collapse runs of spaces, no leading or trailing `-`.

Add tests for those cases and make them pass without breaking the existing ones.

Run it:

```sh
throng run --goal "$(cat TASK.md)" --agents 3
```
