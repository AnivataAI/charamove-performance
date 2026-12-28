# The same movement in Rust

The figure's movement for platforms without a browser, written once. So far it has:

- **Her mouth**: the shapes a line of text asks for, how long the line takes to say, the shapes laid along the line's
  sound, and what each asks of the face.
- **Her idle life**: how a look, a small idle clip and a thinking pose move, and how much of each source of her pose
  plays. What she looks at or plays, and when, is not here: the caller passes in who decides it (the crate's
  `direction` module, the Rust of `FigureDirection`).
- **Her as she speaks**: her mouth along a line that has no sound to go by, how a voice's beats play out, what they do
  to her pose, and how quickly she follows. Which words are stressed, and with what gesture, the caller passes in.
- **Her performing**: what each cue asks of her and how several are laid out, what a touch does to her, her sticker
  faces acted out, and how she bears herself between.
- **Her as a director has her**: what may be asked of her, a pose and a look held and how she gets from one to the next,
  and a score of beats, on her words or at a time, laid over it. The looks and how far each control goes are the
  performance contract's, which the caller reads and passes in.
- **Her in the middle of things**: how what she does gives way to what comes, as far as it can still be moved; which
  performances still reach her; what a pointer does on her; and what her host is asked, and told, of a contact.
- **All of it on her at once**: everything that moves her landed on one face and pose a frame, each as far as it plays.

The TypeScript in `../src` is what it is held to. `fixtures/` is what the TypeScript gives; `cargo test` compares every
number, and `pnpm test` fails when a record is no longer what the TypeScript gives. The mouth is compared exactly (given
finite numbers, and characters known to the Unicode version on both sides); the rest within 1e-9, as exponentials and
sines may end a bit apart. To change either, change both sides and record again:

```sh
RECORD_MOUTH=1 pnpm test   # or RECORD_IDLE=1, RECORD_SPEAKING=1, RECORD_COMPOSE=1, RECORD_PERFORMING=1, RECORD_DIRECTED=1, RECORD_INTERACTING=1
cd rust && cargo test
```

The crate reads no clock, draws no random numbers and has no dictionary: the caller passes in the time, the chances and
how Chinese characters read.
