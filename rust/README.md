# The same movement in Rust

The figure's movement for platforms without a browser, written once. So far it has her mouth: the shapes a line of text
asks for, how long the line takes to say, the shapes laid along the line's sound, and what each asks of the face.

The TypeScript in `../src` is what it is held to. `fixtures/mouth.json` is what the TypeScript gives for a set of lines
and sounds; `cargo test` compares every number exactly (given finite numbers, and characters known to the Unicode version on both sides), and `pnpm test` fails when the record is no longer what the
TypeScript gives. To change the mouth, change both and record again:

```sh
RECORD_MOUTH=1 pnpm test
cd rust && cargo test
```

The crate reads no clock and has no dictionary: the caller passes in how Chinese characters read.
