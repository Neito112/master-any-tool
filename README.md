# Master Any Tool

Học lý thuyết thành mạng suy luận vận hành mọi công cụ.

Learn theory as a tracker/action/verifier network that operates any tool.

Most "learn anything" systems teach a human: knowledge maps, Socratic
explanations, quizzes, spaced repetition. Master Any Tool teaches an
**agent to operate**: theory from real teaching sources is distilled into
trackers that read the state of real work, actions bound to concrete tool
operations, and verifiers that check real output.

```text
Teaching sources (books, docs, standards, approved real work)
  -> trackers: observable questions + measurable criteria
  -> actions then/else bound to tool operations
  -> verifiers: evidence the state changed correctly
  -> failure bans that path and switches to a fallback
  -> proven paths are cached as episodes
```

Unknown is a valid state: it forces source research or one question only
the user can decide. Guessing instead of researching is a defect. A topic
is not "learned" until the network has run on a first real task and the
verifier passed on the real artifact.

A tracker is knowledge plus real images of the state it measures, not
prose alone. Co-checking decomposes an input into component trackers and
passes only when every component passes its criteria at once — one
failure blocks the whole result, no averaging. Cross-verification: every
tracker failure requires finding its root cause and relearning the
related knowledge before retrying. Re-verification checks results again
against learned knowledge and each tracker's error probability
(proof level, failure history, evidence confidence); low-proof trackers
need an independent second check before their result is trusted.

Composite trackers nest component trackers, so results expand
combinatorially and co-checking covers every descendant. Per-tracker and
per-field confidence caps trust at the weakest field. A progress
watchdog hard-fails work that shows no measurable progress past its
stall threshold (default 600s). A durable ban ledger persists banned
paths across runs; taking a banned action blocks co-check.

Changing tools does not change the reasoning network. Image generation,
drawing software, Blender, code, browsers, games, spreadsheets — only the
action executor and its verifier change.

## Usage

```bash
# Scaffold a network for a topic + tool
master-any-tool init --topic "material surfaces" --team design \
  --tool "image generation + compositing" --out ./my-network

# Fill network.json from real teaching sources, then validate.
# Missing sources, criteria, verifiers, fallbacks, real evidence images,
# proof levels, or a first real task that passed => BLOCK (exit 2).
master-any-tool check --network ./my-network/network.json

# Co-check one input: every component tracker must pass at once
master-any-tool co-check --network ./my-network/network.json \
  --input ./result.json --require-all

# Record a tracker failure with root cause + relearned knowledge
master-any-tool record-fail --network ./my-network/network.json \
  --tracker <id> --cause "<root cause>" --relearned "<knowledge relearned>"

# Re-verify: low-proof / high error-probability trackers need a second check
master-any-tool reverify --network ./my-network/network.json \
  --second-check <tracker-id>

# Walk the graph by tracker state for a concrete request
master-any-tool plan --network ./my-network/network.json \
  --request "make a leather surface with the approved logo" \
  --state <tracker-id>=known
```

`SKILL.md` is the agent skill: it activates by default whenever the user
asks the agent to learn, research, or work in a domain without a proven
tracker network yet.

## License

MIT

## Build

```bash
cargo build --release
./target/release/master-any-tool check --network tests/be-mat/network.json
```

Written in Rust. Python is only used where an ecosystem forces it, as a
thin bridge; the reasoning and verification core stays Rust.
