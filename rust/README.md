# The same movement in Rust

The figure's movement for platforms without a browser, written once. So far it has:

- **Her mouth**: the shapes a line of text asks for, how long the line takes to say, the shapes laid along the line's
  sound, and what each asks of the face.
- **Her idle life**: how a look, a small idle clip and a thinking pose move, and how much of each source of her pose
  plays. What she looks at or plays, and when, is not here: the caller passes in who decides it (the crate's
  `direction` module, the Rust of `FigureDirection`).

The TypeScript in `../src` is what it is held to. `fixtures/` is what the TypeScript gives; `cargo test` compares every
number, and `pnpm test` fails when a record is no longer what the TypeScript gives. The mouth is compared exactly (given
finite numbers, and characters known to the Unicode version on both sides); idle life within 1e-9, as exponentials and
sines may end a bit apart. To change either, change both sides and record again:

```sh
RECORD_MOUTH=1 pnpm test   # or RECORD_IDLE=1
cd rust && cargo test
```

The crate reads no clock, draws no random numbers and has no dictionary: the caller passes in the time, the chances and
how Chinese characters read.
