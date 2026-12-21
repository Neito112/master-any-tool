# master-any-tool: Agent Tool Generation

## Purpose

master-any-tool is a lightweight tool-generation discipline for agents. It is the small, focused sibling of Cortex.

Cortex is the full operating brain: memory, recall leases, workflow law, roles, verification gates, mode lending, rescue storage, and display surfaces.

master-any-tool does only one thing: **turn learning and operation into reusable tools**.

Use it when an agent must learn software, a website, a device, a game surface, a design application, a CAD workflow, a data pipeline, or any repeated task where reading instructions is not enough.

## Non-goals

master-any-tool is not:

- a full memory store;
- a note-taking system;
- a hologram card or dashboard;
- a cloud mode marketplace;
- a replacement for Cortex;
- a prompt collection;
- a macro recorder that blindly replays coordinates.

If the work needs durable memory, recall enforcement, team roles, or operating law, use Cortex. If the work needs fast, accurate tool generation during learning, use master-any-tool.

## Core law

Learning is tool generation.

When an agent learns, it must produce three things at the same time:

1. measurable criteria for success;
2. a checklist or gate that can verify the result;
3. a reusable tool node, tool chain, or tool graph that performs the learned operation.

Notes without tools are incomplete. Tools without verifiers are unsafe. Verifiers without fresh state are theater.

## Tool shape

A tool is not one long script. A tool is a graph of small specialist nodes.

Each node should have:

- one responsibility: sense, decide by rule, act, verify, repair, or report;
- typed inputs and outputs;
- preconditions;
- a sensor source when state matters;
- a verifier when action matters;
- a lease and deadline when the node can block, wait, click, type, move, or spend resources;
- a fallback or replacement node when failure is recoverable;
- evidence from real samples, hard cases, and held-out checks.

Nodes link by data edges and condition edges. Parameters are interpolated from the user prompt, task script, and fresh state. The agent reads the script once, compiles the graph, then executes the chain with **0 intermediate reasoning tokens**.

Return to the agent only when:

- state is strange or missing;
- a gate fails and no fallback can recover;
- a new decision is required;
- the tool graph reaches a verified result.

## Sensor, tool, verifier

Separate these roles strictly.

### Sensor

Sensors return raw state only. They do not infer intent.

Good sensor outputs:

- accessibility tree node, role, name, bounds, state;
- DOM element identity and visibility;
- OCR text with bounding boxes and confidence;
- template match location and score;
- window title, process state, file hash, timestamp;
- frame identifier and capture time;
- API response fields exactly as returned.

Every sensor reading needs freshness. Stale or missing state means **unknown**, and unknown means **zero action**.

### Tool

Tools act. They should be small, named by operation, and cancelable.

Examples:

- open target application;
- focus verified window;
- click verified control;
- type into verified field;
- export file with chosen format;
- run compiler;
- capture fresh frame;
- compare image regions;
- move object by measured delta.

A tool must not guess its target from memory when a sensor can verify the target now.

### Verifier

Verifiers check fresh state after action. They do not trust the action log.

A verifier answers one question: did the world change in the required way?

Examples:

- file exists, size changed, hash matches expected class;
- UI state changed to the target state;
- text appears in the correct region;
- object bounds moved by the requested delta;
- compiler exits successfully and artifact timestamp is fresh;
- screenshot region matches the reference within tolerance;
- API returns the created object with expected fields.

## Reflex loop

For real-time or semi-real-time operation, use a reflex loop:

1. Sensor returns fresh raw state with TTL.
2. Rule or compiled graph selects a ready tool.
3. Tool runs under lease and deadline.
4. If state becomes stale, strange, or contradictory, cancel immediately.
5. Replace with fallback tool or stop safely.
6. Verifier reads fresh state.
7. Failure creates a repair task for the exact node that failed.

Do not let a long reasoning chain sit between sensing and acting when the operation is time-sensitive. Reasoning belongs in learning, compilation, repair, and gate design. Execution should be fast and deterministic.

## Learning procedure

### 1. Define the output standard

Before touching the tool, define what good output looks like in measurable terms.

Include:

- target artifact or state;
- dimensions, format, naming, location;
- quality criteria;
- forbidden shortcuts;
- evidence required;
- failure examples.

### 2. Find the correct method first

Research the standard method and ready tools before inventing a workaround.

Prefer:

- official APIs;
- accessibility trees and UI automation;
- deterministic CLI commands;
- native export/import;
- structured file formats;
- existing libraries with clear licenses.

Use OCR, template matching, or vision models only when structured state is unavailable or insufficient.

### 3. Split into specialist nodes

Break the work into small nodes. Each node should be independently testable.

Bad: `do_the_whole_task.py`

Good:

- `sense_window`
- `verify_target_control`
- `open_menu`
- `select_export_format`
- `set_output_path`
- `run_export`
- `verify_artifact`
- `repair_missing_dialog`

### 4. Build the graph

Link nodes by conditions:

- if sensor state A, run tool B;
- if verifier fails with error class C, run repair D;
- if state is unknown, stop and re-sense;
- if deadline expires, cancel and replace.

Interpolate parameters from the prompt and fresh state. Do not hard-code coordinates, names, or paths when a sensor or parameter can supply them.

### 5. Test with real samples

Use real samples, not only synthetic examples.

Dataset minimum:

- normal cases;
- hard cases;
- hard negatives that look similar but must not trigger action;
- failure cases already seen;
- held-out fresh cases not used while building the tool.

### 6. Held-out gate

A tool is not trusted until it passes held-out verification.

Held-out means:

- source or task variant not used during construction;
- fresh state, not cached screenshots or stale files;
- verifier independent from the action path;
- result compared with the output standard;
- failure recorded as a new hard case.

If held-out fails, repair the node, not the report.

### 7. Distill and clean

After the tool passes, keep:

- node graph;
- parameter schema;
- sensor and verifier definitions;
- applicability conditions;
- known limits;
- held-out evidence summary;
- hashes or references for required assets.

Delete intermediate test products that no longer teach anything. Keep only what makes the next run faster, safer, or more accurate.

## Routing by surface

Choose sensors and tools by surface:

| Surface | First choice | Fallback |
|---|---|---|
| Web app | DOM/accessibility tree | OCR/template for canvas |
| Windows app | UI Automation | OCR/template for self-drawn UI |
| Canvas/game | OCR/text regions, template markers | vision model for objects |
| File workflow | filesystem metadata/hash | content parser |
| CLI/API | exit code + structured output | log parser with strict schema |
| Design/CAD | native object model/API | rendered image comparison |

Do not run every sensor at once by default. Route to the lightest accurate sensor for the surface.

## Failure handling

Failure is data.

When a node fails, record:

- fresh state before action;
- tool and parameters used;
- verifier result;
- error class;
- root cause hypothesis;
- repair node or replacement tool;
- recheck result on the same failing case.

Do not retry blindly. Do not widen the task to hide the failure. Do not report success from logs alone.

## Replacement law

Replace an old method only when the new method is verified.

Verified means:

- real-work evidence or held-out pass;
- comparison against the old method;
- applicability conditions;
- known limits;
- rollback or fallback path.

Without verification, version the new method and keep the old one available.

## Agent checklist

Before acting:

- output standard defined;
- correct method researched;
- sensor chosen by surface;
- fresh state available;
- target verified;
- tool node small and cancelable;
- verifier defined;
- fallback defined;
- deadline defined.

During action:

- state still fresh;
- no stale or unknown target;
- cancel on contradiction;
- replace tool when recoverable;
- stop safely when not recoverable.

After action:

- verifier reads fresh state;
- evidence captured;
- failure becomes hard case;
- tool graph updated only after verification;
- test products cleaned after distillation.

## Summary

master-any-tool makes agents learn by building tools.

Sense raw state. Act with small specialist nodes. Verify with fresh state. Cancel and replace fast. Prove with held-out cases. Keep the graph, delete the clutter.

That is the lightweight Cortex idea: less brain, more reflex.

## Purpose, plan, axis — before generating any tool

- **Purpose is the verification criterion.** State what the tool must achieve in measurable terms before building; the verifier checks purpose, not activity.
- **Read the feature content first, compose the plan, then build.** Never code from chat context alone; read the standard notes/spec for the exact software, then write the node plan.
- **Axis from the software itself.** For 3D/CAD/game tools, derive handedness, up, forward, and rotation sign from that exact software/object. No shared axis convention; copying signs between systems reverses rotation.
- **Registered artifact or it is not a tool.** Keep artifact + SHA-256, entrypoint, input/output schema, verifier artifact + hash, conditions, sealed held-out evidence. Run only registered name+hash; validate output; verifier on fresh state.
- **100% Rust operating layer.** Tool generation, execution, and checking are Rust; Python only at a proven forced library boundary, thin, never the product path. No hand-written one-off product code: learn the rule, generate the reusable Rust tool, then call it.
- **Storage discipline:** measure before/after heavy work, clean own temp/cache/target, archive products with hash + location, free the work machine.

## Causal routing tool per knowledge node

- Knowledge atoms link without quota: every real same-field relation, typed
  (causal/gate/applies/replaces/evidence/blocks-error/contrasts/related),
  with the reason sentence and a routing weight.
- Each node is its own routing tool: intent in, ranked neighbors out
  (relation, direction, reason, cost), unlimited degree by default.
- Route before reading: inverted-index candidate search, milestone ranking,
  bidirectional Dijkstra loading edges per opened node. Never load the whole
  graph or the whole knowledge block into context to find one path.
- Benchmark routing on >10,000 nodes against the old full-scan algorithm on
  the same fixture; report wall-clock and token savings separately.

## Enforcement closure 2026-12-18 night
Generated tools run only through signed registry manifests; sensor state has
TTL and stale means zero action; graph/swarm cancel-replace with fallback and
verifier; entitlement/catalog/tool-pack signatures use pinned keys and fail
closed; identity proof binds five role keys; held-out is sealed before work
and checked in a sandbox; audit is hash-chained. Causal per-node routing and
unlimited typed links remain the knowledge layer.
