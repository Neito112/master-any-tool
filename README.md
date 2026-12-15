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

## Lưu ý cho người dùng / Note for users

Agent khi học rất tập trung và có thể tiêu tốn rất nhiều token nếu một
model suy luận mạnh phải tự tìm kiếm, đọc hàng loạt tài liệu, dựng mạng
và phán quyết trong cùng một vòng. Hãy phân chia vận hành trước khi học:
việc nhẹ tìm kiếm/trích xuất/phân loại giao cho model nhẹ hoặc search/tool
(`scout`), việc biến bằng chứng thành tracker/code thường giao cho model
cân bằng (`standard`), và chỉ dành model suy luận mạnh (`deep`) cho khóa
tiêu chí, phân xử mâu thuẫn, tìm nguyên nhân gốc và phán quyết cuối.
Ngân sách mặc định là 55/25/20. Các tầng chỉ trao nhau gói bằng chứng
gọn, không trao toàn bộ lịch sử chat hay kho tài liệu thô. Chạy
`master-any-tool route` cho từng việc con để quyết tầng và trần token;
đo token thật theo tầng rồi hiệu chỉnh tỉ lệ theo số liệu của bạn.

When learning, an agent can consume a large number of tokens if one
strong reasoning model searches, reads bulk material, builds the network
and judges the result in a single pass. Route the work first: light
search/extraction/classification goes to a light model or search/tool
(`scout`), evidence-to-tracker work and routine code go to a balanced
model (`standard`), and the strongest reasoning model (`deep`) is
reserved for locking criteria, resolving conflicts, root-causing failures
and final judgement. The default budget split is 55/25/20. Tiers exchange
compact evidence packets, never the full chat history or raw corpus. Run
`master-any-tool route` for each subtask to choose its tier and token
caps, then measure real token use by tier and tune the split.

### Lời khuyên: tự setup bộ nhớ thứ hai riêng

Nên tự setup một bộ nhớ thứ hai riêng cho agent. Sau nhiều vòng học,
tracker, bằng chứng, tiêu chí, lỗi đã mắc và episode đã proof sẽ rất đồ
sộ; giữ tất cả trong context khiến agent tràn ngữ cảnh, quên chuẩn cũ và
tốn token đọc lại. Bộ nhớ thứ hai giữ kiến thức bền ngoài context: mỗi
đầu việc một nhánh, mỗi chủ đề một ghi chú chuẩn duy nhất, quyết định
ghi thành tiêu chí đo được. Trước nhiệm vụ, agent chỉ tra và nạp đúng
đoạn ký ức liên quan; sau nhiệm vụ, ghi trạng thái, kết quả đã kiểm và
việc còn nợ vào đúng nhánh rồi giải phóng context phần đã ghi. Không lưu
mật khẩu, khóa API hay dữ liệu bí mật trong bộ nhớ này.

Phương án phù hợp:

- [Obsidian](https://obsidian.md/) — lựa chọn nên thử trước: vault
  Markdown local, liên kết hai chiều, agent đọc/ghi trực tiếp bằng file.
- [Logseq](https://logseq.com/) — local-first, ghi theo block, backlink
  và truy vấn; hợp người thích nhật ký/outliner.
- [Foam](https://github.com/foambubble/foam) — Markdown trong VS Code,
  hợp lập trình viên muốn bộ nhớ nằm cạnh repo và quản lí bằng Git.
- [Joplin](https://joplinapp.org/) — mã nguồn mở, đồng bộ nhiều thiết
  bị và mã hóa đầu cuối; hợp khi ưu tiên ghi chú đồng bộ.
- [Notion](https://www.notion.com/) — workspace cloud có page/database,
  hợp đội cùng xem và sửa; agent cần connector/API để truy cập.
- [Letta](https://docs.letta.com/agent-sdk/memory) — bộ nhớ dành riêng
  cho agent có trạng thái; hợp khi tự dựng runtime agent.

### Recommendation: set up your own second memory

Set up a dedicated second memory for the agent. After many learning
rounds, trackers, evidence, criteria, failures and proven episodes grow
far beyond a healthy context window; keeping everything in context
causes overflow, forgotten standards and repeated token spend. A second
memory keeps durable knowledge outside context: one branch per work
stream, one canonical note per topic, and decisions recorded as
measurable criteria. Before a task, the agent retrieves only the
relevant memory segment; after the task, it records status, verified
results and remaining debts in the right branch, then releases that
context. Never store passwords, API keys or secrets in this memory.

Suitable options:

- [Obsidian](https://obsidian.md/) — try this first: a local Markdown
  vault with bidirectional links that agents can read and write as files.
- [Logseq](https://logseq.com/) — local-first blocks, backlinks and
  queries for people who prefer journals and outlining.
- [Foam](https://github.com/foambubble/foam) — Markdown inside VS Code
  for developers who want memory beside the repo, managed with Git.
- [Joplin](https://joplinapp.org/) — open source, multi-device sync and
  end-to-end encryption when synced notes matter most.
- [Notion](https://www.notion.com/) — a cloud workspace of pages and
  databases for teams; the agent needs a connector or API to access it.
- [Letta](https://docs.letta.com/agent-sdk/memory) — memory built for
  stateful agents when you run your own agent runtime.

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

After learning completes, knowledge is not shelved: each tracker stays
attached to what was learned, and every new request is decomposed into
components. A component related to learned knowledge activates its
tracker/action/verifier (`master-any-tool apply`), the agent judges
right/wrong from the learned criteria before acting, verifies, sweeps
same-kind errors, and logs the application (`record-application`).
Trackers declare `trigger_cues` so future requests can call them back;
proof 2+ requires a logged PASS application. Failure means root-cause,
relearn, and extend the cues/trackers before retrying.

Changing tools does not change the reasoning network. Image generation,
drawing software, Blender, code, browsers, games, spreadsheets — only the
action executor and its verifier change.

Learning is token-hungry, so work is routed by tier: `scout` (cheapest
fast model or search/tool only) finds and extracts evidence, `standard`
turns evidence packets into trackers, routine code and drafts, and
`deep` (strongest reasoning) only locks criteria, resolves conflicts,
root-causes failures and makes final judgements. Default budget shares
are 55/25/20. Tiers exchange compact evidence packets, never the full
chat history or raw corpus; after a deep decision, execution drops back
to scout/standard.

## Apply learned knowledge to every new request

Learning does not end when the network passes its gate. Each tracker
stays attached to the knowledge it distilled, declaring `trigger_cues`:
the signs in a future request that should wake it up. When a new
request arrives, decompose it into components and run
`master-any-tool apply --situation "<request>"`. Components related to
learned knowledge activate their tracker, action and verifier; the
agent judges right/wrong from the learned criteria before acting,
executes, verifies on the real artifact, sweeps the whole surface for
same-kind errors, and logs the application with
`record-application`. A PASS application earns proof level 2, three
PASS applications proof level 3 — reading sources alone never raises
proof. If no tracker fires for a request inside a learned domain, that
is a network defect: add cues/trackers before acting, do not guess.
A FAIL application requires `record-fail` with root cause and relearned
knowledge before retrying.

## Usage

```bash
# Route each learning subtask before spending reasoning tokens.
# Scores are 0..=3: ambiguity, novelty, consequence, conflict.
master-any-tool route --task "find primary sources" --kind search \
  --ambiguity 1 --novelty 3 --consequence 1 --conflict 0 \
  --budget-tokens 100000
master-any-tool route --task "resolve conflicting standards" --kind reason \
  --ambiguity 2 --novelty 2 --consequence 3 --conflict 2 \
  --budget-tokens 100000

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

# Recognize a new request: activate trackers whose trigger cues match
master-any-tool apply --network ./my-network/network.json \
  --situation "add-label button fell below the label row"

# Log one real application with its same-kind sweep
master-any-tool record-application --network ./my-network/network.json \
  --tracker <id> --situation "..." --decision "..." \
  --evidence "..." --verdict PASS --sibling-sweep "..."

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
