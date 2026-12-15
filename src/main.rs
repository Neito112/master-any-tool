//! Master Any Tool gate: scaffold, validate, co-check, cross-check,
//! re-verify, and traverse a tracker network.
//!
//! A learning request is only "learned" when theory from real sources has
//! been distilled into trackers that each carry real evidence images,
//! measurable criteria, tool actions, verifiers and fallbacks, and the
//! network has run on a first real task whose verdict is PASS.
//!
//! Mechanisms (Tiến 14/12/2026):
//! - Tracker = knowledge + real image evidence of the state it measures.
//! - Co-check (đồng kiểm): an input is decomposed into component trackers;
//!   the result passes only when every component passes simultaneously.
//!   One fail blocks everything; no averaging, no compensation.
//! - Cross-check (kiểm chứng chéo): a failing tracker must record its root
//!   cause and the knowledge relearned before it may run again.
//! - Re-verify (tái kiểm chứng): results are re-checked against learned
//!   knowledge and each tracker's error probability (proof level + fail
//!   history). Low-proof / high-error trackers need a second independent
//!   check before their result is trusted.
//!
//! Cross-fertilised with Paimon's game-learning architecture (Tiến
//! 14/12/2026 01:09, v0.4.0):
//! - Composite trackers: a big tracker contains component trackers
//!   (`children`); outcomes bloom combinatorially over components and
//!   co-check runs over the nested components, not just the parent.
//! - Real confidence per tracker and per data field (`confidence`,
//!   `field_confidence`); the weakest field caps trust in the tracker.
//! - Progress watchdog for learning: no measurable progress past the
//!   threshold is a hard fail — stop and fix the system, don't grind.
//! - Durable ban ledger (`ban_ledger`) persisted in network.json across
//!   runs: banned paths stay banned until expiry, with reason recorded.
//! - Model/token routing (Tiến 14/12/2026 08:09, v0.5.0): learning is
//!   token-hungry, so light search/extraction goes to a scout tier,
//!   transformation/execution to a standard tier, and only ambiguity,
//!   conflict, high consequence or final judgement reaches deep reasoning.
//!   Tiers exchange compact evidence packets, never the full history or
//!   raw corpus.

use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Print one line to stdout, ignoring broken pipe (piping into `head`
/// must not panic).
macro_rules! outln {
    () => {{
        let _ = writeln!(std::io::stdout().lock());
    }};
    ($($arg:tt)*) => {{
        let _ = writeln!(std::io::stdout().lock(), $($arg)*);
    }};
}

const ROOTS: [(&str, &str); 8] = [
    ("goal_context", "Mục tiêu và ngữ cảnh dùng thật là gì?"),
    ("source_standard", "Nguồn/chuẩn khóa nào chi phối việc này?"),
    ("observe_state", "Trạng thái thật hiện tại quan sát được là gì?"),
    ("domain_decision", "Quyết định chuyên môn theo lý thuyết là gì?"),
    ("tool_execution", "Thao tác công cụ cụ thể nào thực thi quyết định?"),
    ("verification", "Bằng chứng nào chứng minh kết quả đạt?"),
    ("failure_fallback", "Fail thì cấm đường nào, chuyển đường nào?"),
    ("episode", "Đường đã proof nào lưu lại cho lần sau?"),
];

/// Proof levels: 0 = not learned, 1 = source read, 2 = ran on real work,
/// 3 = proven repeatedly.
const MAX_PROOF_LEVEL: u8 = 3;
/// Trackers below this proof level need a second independent check.
const TRUSTED_PROOF_LEVEL: u8 = 2;
/// Effective error probability above this needs a second independent check.
const ERROR_PROB_THRESHOLD: f64 = 0.20;
/// Effective confidence (weakest field) below this needs a second check.
const CONFIDENCE_THRESHOLD: f64 = 0.80;
/// Default learning-progress watchdog window: 10 minutes without
/// measurable progress is a hard fail (Paimon's 10-minute rule).
const DEFAULT_STALL_THRESHOLD_SECS: u64 = 600;
/// Data fields that may carry their own real confidence value.
const CONFIDENCE_FIELDS: [&str; 8] = [
    "question",
    "criteria",
    "action_then",
    "action_else",
    "verifier",
    "fallback",
    "evidence_images",
    "source_refs",
];

#[derive(Parser)]
#[command(name = "master-any-tool", about = "Learn theory as a tracker/action/verifier network to operate any tool")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Scaffold a tracker network for a topic + tool
    Init {
        #[arg(long)]
        topic: String,
        #[arg(long)]
        team: String,
        #[arg(long)]
        tool: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Validate a network; incomplete theory/image/proof/first task = BLOCK
    Check {
        #[arg(long)]
        network: PathBuf,
    },
    /// Co-check (đồng kiểm): every component tracker of one input must PASS
    /// simultaneously; one FAIL/UNKNOWN blocks, no compensation
    CoCheck {
        #[arg(long)]
        network: PathBuf,
        /// JSON file: {"input": "...", "results": [{"tracker": id,
        /// "verdict": "PASS|FAIL|UNKNOWN", "evidence": "...",
        /// "cause": "...", "relearned": "...", "second_check": true}]}
        #[arg(long)]
        input: PathBuf,
        /// Require a result for every tracker in the network
        #[arg(long)]
        require_all: bool,
    },
    /// Cross-check (kiểm chứng chéo): record a tracker failure with its root
    /// cause and relearned knowledge before it may run again
    RecordFail {
        #[arg(long)]
        network: PathBuf,
        #[arg(long)]
        tracker: String,
        #[arg(long)]
        cause: String,
        #[arg(long)]
        relearned: String,
    },
    /// Re-verify (tái kiểm chứng): low-proof / high-error trackers need a
    /// second independent check, named via repeated --second-check <id>
    Reverify {
        #[arg(long)]
        network: PathBuf,
        #[arg(long = "second-check")]
        second_check: Vec<String>,
    },
    /// Traverse the tracker graph for a concrete request. Repeat
    /// --state <tracker>=known|unknown|fail; unspecified = known.
    /// unknown/fail stops at that tracker with its else action.
    Plan {
        #[arg(long)]
        network: PathBuf,
        #[arg(long)]
        request: String,
        #[arg(long = "state")]
        state: Vec<String>,
    },
    /// Ban a path/action in the durable ban ledger (persisted in
    /// network.json across runs; survives restarts until expiry)
    Ban {
        #[arg(long)]
        network: PathBuf,
        /// Banned path or action label
        #[arg(long)]
        path: String,
        /// Why it is banned (mandatory, sổ ban bền)
        #[arg(long)]
        reason: String,
        /// Tracker the ban belongs to, if any
        #[arg(long)]
        tracker: Option<String>,
        /// Seconds until the ban expires; omit = permanent until relearned
        #[arg(long)]
        ttl_secs: Option<u64>,
        /// Current epoch seconds (injectable for tests/replay)
        #[arg(long)]
        now: Option<u64>,
    },
    /// List the durable ban ledger: active vs expired bans
    Bans {
        #[arg(long)]
        network: PathBuf,
        #[arg(long)]
        now: Option<u64>,
    },
    /// Progress watchdog for learning: no measurable progress past the
    /// threshold = hard fail, stop and fix the system
    Watchdog {
        #[arg(long)]
        network: PathBuf,
        /// Seconds since the last measurable progress marker
        #[arg(long)]
        since_progress_secs: u64,
        /// Override the network's stall threshold (seconds)
        #[arg(long)]
        threshold_secs: Option<u64>,
    },
    /// Apply (vận dụng lại): given a real situation encountered during
    /// work/learning, activate trackers whose trigger cues match and
    /// print the judgement the agent must make NOW, before acting.
    /// This is the in-process reminder: learning must fire during work,
    /// not only at verification time.
    Apply {
        #[arg(long)]
        network: PathBuf,
        /// Situation just encountered, in plain words
        #[arg(long)]
        situation: String,
    },
    /// Record one real application of a tracker: situation, the
    /// right/wrong judgement made from learned knowledge, evidence,
    /// verdict, and the sibling sweep (rà lỗi cùng loại). A PASS
    /// application is what raises proof; reading alone never does.
    RecordApplication {
        #[arg(long)]
        network: PathBuf,
        #[arg(long)]
        tracker: String,
        #[arg(long)]
        situation: String,
        /// Judgement/decision derived from the learned criteria
        #[arg(long)]
        decision: String,
        #[arg(long)]
        evidence: String,
        /// PASS or FAIL
        #[arg(long)]
        verdict: String,
        /// Same-kind errors swept across the whole surface
        #[arg(long)]
        sibling_sweep: String,
    },
    /// Route one learning subtask to scout / standard / deep reasoning.
    /// Scores are 0..=3. Light search stays light; deep reasoning receives
    /// only a compact evidence packet and a bounded token share.
    Route {
        #[arg(long)]
        task: String,
        /// search|extract|classify|transform|execute|verify|reason
        #[arg(long)]
        kind: String,
        #[arg(long, default_value_t = 0)]
        ambiguity: u8,
        #[arg(long, default_value_t = 0)]
        novelty: u8,
        #[arg(long, default_value_t = 0)]
        consequence: u8,
        #[arg(long, default_value_t = 0)]
        conflict: u8,
        /// Total token budget for the whole learning round.
        #[arg(long, default_value_t = 100_000)]
        budget_tokens: u64,
    },
}

#[derive(Serialize, Deserialize, Default, Clone)]
struct FailRecord {
    #[serde(default)]
    at: String,
    /// Root cause of the failure (kiểm chứng chéo). Empty = BLOCK.
    #[serde(default)]
    cause: String,
    /// Knowledge relearned from the cause. Empty = BLOCK.
    #[serde(default)]
    relearned: String,
}

/// One real application of learned knowledge during work (vận dụng lại).
/// Learning interleaves with doing: each tracker fires when its trigger
/// cues appear in a situation, the agent judges right/wrong from the
/// learned criteria, sweeps same-kind errors, and logs the outcome.
#[derive(Serialize, Deserialize, Default, Clone)]
struct ApplicationRecord {
    #[serde(default)]
    at: String,
    #[serde(default)]
    situation: String,
    #[serde(default)]
    decision: String,
    #[serde(default)]
    evidence: String,
    /// PASS or FAIL
    #[serde(default)]
    verdict: String,
    /// Same-kind sweep result across the whole surface. Empty = BLOCK.
    #[serde(default)]
    sibling_sweep: String,
}

#[derive(Serialize, Deserialize, Default, Clone)]
struct Tracker {
    id: String,
    #[serde(default)]
    question: String,
    #[serde(default)]
    criteria: String,
    #[serde(default)]
    action_then: String,
    #[serde(default)]
    action_else: String,
    #[serde(default)]
    verifier: String,
    #[serde(default)]
    fallback: String,
    #[serde(default)]
    next: String,
    #[serde(default)]
    source_refs: Vec<String>,
    /// Real image evidence of the state this tracker measures (frame,
    /// sample image, product image, real diagram). Missing = BLOCK.
    #[serde(default)]
    evidence_images: Vec<String>,
    /// 0 not learned / 1 source read / 2 ran on real work / 3 proven often.
    #[serde(default)]
    proof_level: u8,
    /// Declared error probability 0..=1; absent = derived from proof+fails.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    error_probability: Option<f64>,
    #[serde(default)]
    fail_history: Vec<FailRecord>,
    /// Composite tracker: ids of component trackers this big tracker
    /// contains. Outcomes bloom combinatorially over components; co-check
    /// must cover the nested components, not just the parent verdict.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    children: Vec<String>,
    /// Real confidence in this tracker as a whole, 0..=1 (detector /
    /// measurement confidence, Paimon §382 style). Absent = derived from
    /// error probability.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    confidence: Option<f64>,
    /// Real confidence per data field, e.g. {"verifier": 0.62}. The
    /// weakest field caps trust in the whole tracker.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    field_confidence: std::collections::BTreeMap<String, f64>,
    /// Situation cues that must activate this tracker during real work
    /// (dấu hiệu kích hoạt). Learned knowledge that never fires is
    /// stored, not learned: proof >= 1 without cues = BLOCK.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    trigger_cues: Vec<String>,
    /// Real applications logged during work. Proof >= 2 requires at
    /// least one PASS application with a sibling sweep.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    application_log: Vec<ApplicationRecord>,
}

/// One durable ban-ledger entry. Persisted inside network.json so bans
/// survive across runs/restarts (Paimon Ledger226 style).
#[derive(Serialize, Deserialize, Default, Clone)]
struct BanRecord {
    /// Banned path or action label.
    #[serde(default)]
    path: String,
    /// Tracker the ban belongs to (empty = network-wide).
    #[serde(default)]
    tracker: String,
    /// Why it is banned. Empty = BLOCK.
    #[serde(default)]
    reason: String,
    /// Epoch seconds when banned.
    #[serde(default)]
    banned_at: u64,
    /// Epoch seconds when the ban expires; None = permanent until the
    /// knowledge is relearned and the entry is removed deliberately.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    expires_at: Option<u64>,
}

impl BanRecord {
    fn is_active(&self, now: u64) -> bool {
        self.expires_at.map(|e| now < e).unwrap_or(true)
    }
}

/// Learning-progress watchdog configuration (Paimon progress_watchdog).
#[derive(Serialize, Deserialize, Clone)]
struct WatchdogConfig {
    /// Seconds without measurable progress before hard fail.
    #[serde(default = "default_stall_threshold")]
    stall_threshold_secs: u64,
}

fn default_stall_threshold() -> u64 {
    DEFAULT_STALL_THRESHOLD_SECS
}

impl Default for WatchdogConfig {
    fn default() -> Self {
        WatchdogConfig {
            stall_threshold_secs: DEFAULT_STALL_THRESHOLD_SECS,
        }
    }
}

impl Tracker {
    fn fail_count(&self) -> usize {
        self.fail_history.len()
    }

    /// Effective error probability: declared value wins; otherwise derived
    /// from proof level plus fail history.
    fn effective_error_probability(&self) -> f64 {
        if let Some(p) = self.error_probability {
            return p.clamp(0.0, 1.0);
        }
        let base = match self.proof_level {
            0 => 0.50,
            1 => 0.30,
            2 => 0.15,
            _ => 0.05,
        };
        (base + 0.05 * self.fail_count() as f64).min(0.95)
    }

    /// Effective confidence: declared tracker confidence (or
    /// 1 - error probability) capped by the weakest field confidence.
    /// One weak field makes the whole tracker untrustworthy.
    fn effective_confidence(&self) -> f64 {
        let base = self
            .confidence
            .unwrap_or_else(|| 1.0 - self.effective_error_probability());
        let weakest_field = self
            .field_confidence
            .values()
            .copied()
            .fold(1.0_f64, f64::min);
        base.min(weakest_field).clamp(0.0, 1.0)
    }

    fn needs_second_check(&self) -> bool {
        self.proof_level < TRUSTED_PROOF_LEVEL
            || self.effective_error_probability() > ERROR_PROB_THRESHOLD
            || self.effective_confidence() < CONFIDENCE_THRESHOLD
    }
}

#[derive(Serialize, Deserialize, Default, Clone)]
struct FirstRealTask {
    #[serde(default)]
    request: String,
    #[serde(default)]
    evidence: String,
    #[serde(default)]
    verdict: String,
}

#[derive(Serialize, Deserialize, Default, Clone)]
struct Network {
    #[serde(default)]
    topic: String,
    #[serde(default)]
    team: String,
    #[serde(default)]
    tool: String,
    #[serde(default)]
    sources: Vec<String>,
    #[serde(default)]
    trackers: Vec<Tracker>,
    #[serde(default)]
    first_real_task: FirstRealTask,
    #[serde(default)]
    episodes: Vec<serde_json::Value>,
    #[serde(default)]
    banned_paths: Vec<String>,
    /// Durable ban ledger persisted across runs (sổ ban bền).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    ban_ledger: Vec<BanRecord>,
    /// Learning-progress watchdog configuration.
    #[serde(default)]
    watchdog: WatchdogConfig,
}

#[derive(Serialize, Deserialize, Default)]
struct CoCheckResult {
    #[serde(default)]
    tracker: String,
    #[serde(default)]
    verdict: String,
    #[serde(default)]
    evidence: String,
    /// Required when verdict is FAIL (kiểm chứng chéo).
    #[serde(default)]
    cause: String,
    /// Required when verdict is FAIL (kiểm chứng chéo).
    #[serde(default)]
    relearned: String,
    /// A second independent check was done (tái kiểm chứng).
    #[serde(default)]
    second_check: bool,
    /// Action/path actually taken; checked against the durable ban ledger.
    #[serde(default)]
    action: String,
}

#[derive(Serialize, Deserialize, Default)]
struct CoCheckInput {
    #[serde(default)]
    input: String,
    #[serde(default)]
    results: Vec<CoCheckResult>,
}

fn is_blank_or_todo(value: &str) -> bool {
    value.trim().is_empty() || value.trim_start().starts_with("TODO")
}

/// All descendant component tracker ids of a composite tracker
/// (recursive, cycle-safe). Outcomes bloom over these components.
fn descendants(network: &Network, root: &str) -> Vec<String> {
    let by_id: HashMap<&str, &Tracker> =
        network.trackers.iter().map(|t| (t.id.as_str(), t)).collect();
    let mut out: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut stack: Vec<String> = by_id
        .get(root)
        .map(|t| t.children.clone())
        .unwrap_or_default();
    while let Some(id) = stack.pop() {
        if !seen.insert(id.clone()) {
            continue;
        }
        if let Some(child) = by_id.get(id.as_str()) {
            stack.extend(child.children.iter().cloned());
        }
        out.push(id);
    }
    out
}

/// Depth of the deepest composite nesting (0 = flat network).
fn composite_depth(network: &Network) -> usize {
    fn depth(network: &Network, id: &str, seen: &mut HashSet<String>) -> usize {
        let Some(tracker) = network.trackers.iter().find(|t| t.id == id) else {
            return 0;
        };
        if tracker.children.is_empty() || !seen.insert(id.to_string()) {
            return 0;
        }
        1 + tracker
            .children
            .iter()
            .map(|c| depth(network, c, &mut seen.clone()))
            .max()
            .unwrap_or(0)
    }
    network
        .trackers
        .iter()
        .map(|t| depth(network, &t.id, &mut HashSet::new()))
        .max()
        .unwrap_or(0)
}

fn now_epoch() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Bans still in force at `now` (durable ledger + legacy banned_paths).
fn active_bans(network: &Network, now: u64) -> Vec<&BanRecord> {
    network
        .ban_ledger
        .iter()
        .filter(|b| b.is_active(now))
        .collect()
}

/// Progress watchdog: no measurable progress past the threshold is a
/// hard fail — stop, fix the system, then run a new window. Moving in
/// circles does not count as progress (Paimon 10-minute rule).
fn watchdog_check(network: &Network, since_progress_secs: u64, threshold: Option<u64>) -> Vec<String> {
    let limit = threshold.unwrap_or(network.watchdog.stall_threshold_secs);
    if limit == 0 {
        return vec!["watchdog: stall threshold must be > 0 seconds".into()];
    }
    if since_progress_secs > limit {
        vec![format!(
            "watchdog HARD FAIL: {since_progress_secs}s without measurable progress exceeds {limit}s threshold — stop, fix tracker/action/system, then start a new window (không mài tiếp)"
        )]
    } else {
        Vec::new()
    }
}

/// Structural + gate validation. Empty problems = learned (PASS).
fn validate(network: &Network) -> Vec<String> {
    let mut problems = Vec::new();
    if network.topic.is_empty() {
        problems.push("missing topic".into());
    }
    if network.tool.is_empty() {
        problems.push("missing tool".into());
    }
    if network.sources.is_empty() {
        problems.push("no teaching sources recorded".into());
    }
    if network.trackers.len() < ROOTS.len() {
        problems.push(format!(
            "only {} trackers, need at least {} roots",
            network.trackers.len(),
            ROOTS.len()
        ));
    }
    // Duplicate ids.
    let mut seen: HashSet<&str> = HashSet::new();
    for tracker in &network.trackers {
        if !seen.insert(tracker.id.as_str()) {
            problems.push(format!("duplicate tracker id '{}'", tracker.id));
        }
    }
    let ids: HashSet<&str> = network.trackers.iter().map(|t| t.id.as_str()).collect();
    let by_id: HashMap<&str, &Tracker> =
        network.trackers.iter().map(|t| (t.id.as_str(), t)).collect();
    for tracker in &network.trackers {
        let fields: [(&str, &str); 7] = [
            ("question", &tracker.question),
            ("criteria", &tracker.criteria),
            ("action_then", &tracker.action_then),
            ("action_else", &tracker.action_else),
            ("verifier", &tracker.verifier),
            ("fallback", &tracker.fallback),
            ("next", &tracker.next),
        ];
        for (field, value) in fields {
            if value.is_empty() {
                problems.push(format!("tracker {}: missing {field}", tracker.id));
            } else if value.starts_with("TODO") {
                problems.push(format!("tracker {}: {field} still TODO", tracker.id));
            }
        }
        if tracker.source_refs.is_empty() {
            problems.push(format!("tracker {}: missing source_refs", tracker.id));
        }
        // Tracker = knowledge + real image evidence. Missing = not learned.
        if tracker.evidence_images.is_empty()
            || tracker.evidence_images.iter().all(|i| is_blank_or_todo(i))
        {
            problems.push(format!(
                "tracker {}: missing evidence_images (real image of the measured state)",
                tracker.id
            ));
        }
        if tracker.proof_level > MAX_PROOF_LEVEL {
            problems.push(format!(
                "tracker {}: proof_level {} out of range 0..={MAX_PROOF_LEVEL}",
                tracker.id, tracker.proof_level
            ));
        } else if tracker.proof_level == 0 {
            problems.push(format!(
                "tracker {}: proof_level 0 (not learned yet)",
                tracker.id
            ));
        }
        // Vận dụng lại: knowledge must declare when it fires, and proof
        // from real work must show real applications, not just reading.
        if tracker.proof_level >= 1
            && (tracker.trigger_cues.is_empty()
                || tracker.trigger_cues.iter().all(|c| is_blank_or_todo(c)))
        {
            problems.push(format!(
                "tracker {}: missing trigger_cues (dấu hiệu kích hoạt vận dụng lại)",
                tracker.id
            ));
        }
        if tracker.proof_level >= 2
            && !tracker.application_log.iter().any(|a| {
                a.verdict.eq_ignore_ascii_case("PASS")
                    && !is_blank_or_todo(&a.situation)
                    && !is_blank_or_todo(&a.decision)
                    && !is_blank_or_todo(&a.evidence)
                    && !is_blank_or_todo(&a.sibling_sweep)
            })
        {
            problems.push(format!(
                "tracker {}: proof_level >= 2 without a PASS application_log entry (vận dụng việc thật + rà lỗi cùng loại)",
                tracker.id
            ));
        }
        for (i, app) in tracker.application_log.iter().enumerate() {
            if is_blank_or_todo(&app.sibling_sweep) {
                problems.push(format!(
                    "tracker {}: application_log[{i}] missing sibling_sweep (rà lỗi cùng loại)",
                    tracker.id
                ));
            }
            if !app.verdict.eq_ignore_ascii_case("PASS")
                && !app.verdict.eq_ignore_ascii_case("FAIL")
            {
                problems.push(format!(
                    "tracker {}: application_log[{i}] verdict must be PASS or FAIL",
                    tracker.id
                ));
            }
        }
        if let Some(p) = tracker.error_probability {
            if !(0.0..=1.0).contains(&p) {
                problems.push(format!(
                    "tracker {}: error_probability {p} out of range 0..=1",
                    tracker.id
                ));
            }
        }
        // Cross-check: every recorded failure needs cause + relearned.
        for (i, fail) in tracker.fail_history.iter().enumerate() {
            if is_blank_or_todo(&fail.cause) {
                problems.push(format!(
                    "tracker {}: fail_history[{i}] missing cause (kiểm chứng chéo)",
                    tracker.id
                ));
            }
            if is_blank_or_todo(&fail.relearned) {
                problems.push(format!(
                    "tracker {}: fail_history[{i}] missing relearned knowledge (kiểm chứng chéo)",
                    tracker.id
                ));
            }
        }
        if !tracker.next.is_empty() && tracker.next != "done" && !ids.contains(tracker.next.as_str()) {
            problems.push(format!(
                "tracker {}: next '{}' not in network",
                tracker.id, tracker.next
            ));
        }
        // Composite tracker: children must exist, not be itself, no dupes.
        let mut child_seen: HashSet<&str> = HashSet::new();
        for child in &tracker.children {
            if child == &tracker.id {
                problems.push(format!(
                    "tracker {}: composite child is itself",
                    tracker.id
                ));
            } else if !ids.contains(child.as_str()) {
                problems.push(format!(
                    "tracker {}: composite child '{child}' not in network",
                    tracker.id
                ));
            }
            if !child_seen.insert(child.as_str()) {
                problems.push(format!(
                    "tracker {}: duplicate composite child '{child}'",
                    tracker.id
                ));
            }
        }
        // Real confidence per tracker and per field must be in range and
        // name real data fields (Paimon §382 detector confidence).
        if let Some(c) = tracker.confidence {
            if !(0.0..=1.0).contains(&c) {
                problems.push(format!(
                    "tracker {}: confidence {c} out of range 0..=1",
                    tracker.id
                ));
            }
        }
        for (field, value) in &tracker.field_confidence {
            if !CONFIDENCE_FIELDS.contains(&field.as_str()) {
                problems.push(format!(
                    "tracker {}: field_confidence key '{field}' is not a data field",
                    tracker.id
                ));
            }
            if !(0.0..=1.0).contains(value) {
                problems.push(format!(
                    "tracker {}: field_confidence[{field}] {value} out of range 0..=1",
                    tracker.id
                ));
            }
        }
    }
    // Composite nesting must be acyclic (a big tracker cannot contain
    // itself through descendants).
    for tracker in &network.trackers {
        if descendants(network, &tracker.id)
            .iter()
            .any(|d| d == &tracker.id)
        {
            problems.push(format!(
                "composite cycle: tracker {} contains itself through children",
                tracker.id
            ));
        }
    }
    // Durable ban ledger entries must be complete and sane.
    for (i, ban) in network.ban_ledger.iter().enumerate() {
        if is_blank_or_todo(&ban.path) {
            problems.push(format!("ban_ledger[{i}]: missing banned path"));
        }
        if is_blank_or_todo(&ban.reason) {
            problems.push(format!(
                "ban_ledger[{i}] ({}): missing reason (sổ ban bền)",
                ban.path
            ));
        }
        if !ban.tracker.is_empty() && !ids.contains(ban.tracker.as_str()) {
            problems.push(format!(
                "ban_ledger[{i}]: tracker '{}' not in network",
                ban.tracker
            ));
        }
        if let Some(expires) = ban.expires_at {
            if expires <= ban.banned_at {
                problems.push(format!(
                    "ban_ledger[{i}] ({}): expires_at must be after banned_at",
                    ban.path
                ));
            }
        }
    }
    if network.watchdog.stall_threshold_secs == 0 {
        problems.push("watchdog stall_threshold_secs must be > 0".into());
    }
    // Cycle detection over `next` edges.
    for tracker in &network.trackers {
        let mut path: Vec<&str> = Vec::new();
        let mut cur: &str = tracker.id.as_str();
        loop {
            if path.contains(&cur) {
                problems.push(format!(
                    "cycle in tracker graph: {} -> {cur}",
                    path.join(" -> ")
                ));
                break;
            }
            path.push(cur);
            match by_id.get(cur) {
                Some(t) if t.next != "done" && ids.contains(t.next.as_str()) => {
                    cur = t.next.as_str();
                }
                _ => break,
            }
        }
    }
    problems.dedup();
    // First real task: only a PASS verdict counts as learned.
    let task = &network.first_real_task;
    for (field, value) in [
        ("request", &task.request),
        ("evidence", &task.evidence),
        ("verdict", &task.verdict),
    ] {
        if value.is_empty() {
            problems.push(format!(
                "first_real_task missing {field} (not learned until run on real work)"
            ));
        }
    }
    if !task.verdict.is_empty() {
        match task.verdict.to_uppercase().as_str() {
            "PASS" => {}
            "BLOCK" => problems.push(
                "first_real_task verdict is BLOCK (not learned until real work passes)".into(),
            ),
            _ => problems.push("first_real_task verdict must be PASS or BLOCK".into()),
        }
    }
    problems
}

/// Co-check (đồng kiểm) + cross-check + re-verify over one input's
/// component trackers. Empty problems = PASS; any component FAIL/UNKNOWN
/// blocks the whole input, no compensation.
fn co_check(network: &Network, input: &CoCheckInput, require_all: bool) -> Vec<String> {
    let mut problems = Vec::new();
    if input.results.is_empty() {
        problems.push("co-check: no component tracker results".into());
        return problems;
    }
    let by_id: HashMap<&str, &Tracker> =
        network.trackers.iter().map(|t| (t.id.as_str(), t)).collect();
    let mut covered: HashSet<&str> = HashSet::new();
    for result in &input.results {
        let Some(tracker) = by_id.get(result.tracker.as_str()) else {
            problems.push(format!(
                "co-check: tracker '{}' not in network",
                result.tracker
            ));
            continue;
        };
        if !covered.insert(tracker.id.as_str()) {
            problems.push(format!(
                "co-check: duplicate result for tracker '{}'",
                tracker.id
            ));
            continue;
        }
        if is_blank_or_todo(&result.evidence) {
            problems.push(format!(
                "co-check tracker {}: missing evidence",
                tracker.id
            ));
        }
        match result.verdict.to_uppercase().as_str() {
            "PASS" => {
                // Re-verify: low-proof / high-error needs a second check.
                if tracker.needs_second_check() && !result.second_check {
                    problems.push(format!(
                        "co-check tracker {}: proof_level {} error_probability {:.2} requires second independent check (tái kiểm chứng)",
                        tracker.id,
                        tracker.proof_level,
                        tracker.effective_error_probability()
                    ));
                }
            }
            "FAIL" => {
                problems.push(format!(
                    "co-check tracker {}: FAIL blocks the whole input (đồng kiểm, no compensation)",
                    tracker.id
                ));
                // Cross-check: cause + relearned knowledge are mandatory.
                if is_blank_or_todo(&result.cause) {
                    problems.push(format!(
                        "co-check tracker {}: FAIL without root cause (kiểm chứng chéo)",
                        tracker.id
                    ));
                }
                if is_blank_or_todo(&result.relearned) {
                    problems.push(format!(
                        "co-check tracker {}: FAIL without relearned knowledge (kiểm chứng chéo)",
                        tracker.id
                    ));
                }
            }
            "UNKNOWN" => problems.push(format!(
                "co-check tracker {}: UNKNOWN blocks the whole input (tra nguồn, không đoán)",
                tracker.id
            )),
            other => problems.push(format!(
                "co-check tracker {}: verdict '{other}' must be PASS, FAIL or UNKNOWN",
                tracker.id
            )),
        }
    }
    // Composite trackers: a parent verdict never substitutes for its
    // nested components. Every descendant component must have its own
    // result in the same co-check (đồng kiểm trên tracker lồng nhau).
    for result in &input.results {
        for descendant in descendants(network, &result.tracker) {
            if !covered.contains(descendant.as_str()) {
                problems.push(format!(
                    "co-check composite {}: nested component {descendant} has no result (parent verdict does not substitute)",
                    result.tracker
                ));
            }
        }
        // Durable ban ledger: taking a banned action blocks the input.
        if !result.action.trim().is_empty() {
            for ban in active_bans(network, now_epoch()) {
                if ban.path == result.action
                    && (ban.tracker.is_empty() || ban.tracker == result.tracker)
                {
                    problems.push(format!(
                        "co-check tracker {}: action '{}' is in the durable ban ledger ({})",
                        result.tracker, result.action, ban.reason
                    ));
                }
            }
            if network.banned_paths.iter().any(|p| p == &result.action) {
                problems.push(format!(
                    "co-check tracker {}: action '{}' is a banned path",
                    result.tracker, result.action
                ));
            }
        }
    }
    if require_all {
        for tracker in &network.trackers {
            if !covered.contains(tracker.id.as_str()) {
                problems.push(format!(
                    "co-check: tracker {} has no result (require-all)",
                    tracker.id
                ));
            }
        }
    }
    problems
}

/// Re-verify (tái kiểm chứng): every low-proof / high-error tracker must be
/// named in `second_checked`. Also surfaces incomplete fail records.
fn reverify(network: &Network, second_checked: &HashSet<String>) -> Vec<String> {
    let mut problems = Vec::new();
    for tracker in &network.trackers {
        for (i, fail) in tracker.fail_history.iter().enumerate() {
            if is_blank_or_todo(&fail.cause) || is_blank_or_todo(&fail.relearned) {
                problems.push(format!(
                    "tracker {}: fail_history[{i}] incomplete cause/relearned (kiểm chứng chéo)",
                    tracker.id
                ));
            }
        }
        if tracker.needs_second_check() && !second_checked.contains(&tracker.id) {
            problems.push(format!(
                "tracker {}: proof_level {} fails {} error_probability {:.2} requires second independent check (tái kiểm chứng)",
                tracker.id,
                tracker.proof_level,
                tracker.fail_count(),
                tracker.effective_error_probability()
            ));
        }
    }
    for id in second_checked {
        if !network.trackers.iter().any(|t| &t.id == id) {
            problems.push(format!("second-check tracker '{id}' not in network"));
        }
    }
    problems
}

#[derive(Debug, PartialEq)]
enum StepState {
    Known,
    Unknown,
    Fail,
}

#[derive(Debug)]
struct PlanStep {
    tracker_id: String,
    state: StepState,
}

/// Traverse the graph from the first tracker following `next`, choosing the
/// then branch for known and stopping with the else branch on
/// unknown/fail. Returns steps plus an optional stop reason.
fn traverse(
    network: &Network,
    states: &HashMap<String, StepState>,
) -> Result<(Vec<PlanStep>, Option<String>), String> {
    let by_id: HashMap<&str, &Tracker> =
        network.trackers.iter().map(|t| (t.id.as_str(), t)).collect();
    let Some(first) = network.trackers.first() else {
        return Err("network has no trackers".into());
    };
    let mut steps = Vec::new();
    let mut visited: HashSet<&str> = HashSet::new();
    let mut cur: &Tracker = first;
    loop {
        if !visited.insert(cur.id.as_str()) {
            return Err(format!("cycle in tracker graph at '{}'", cur.id));
        }
        let state = match states.get(&cur.id) {
            Some(StepState::Unknown) => StepState::Unknown,
            Some(StepState::Fail) => StepState::Fail,
            _ => StepState::Known,
        };
        let stop = match state {
            StepState::Unknown => Some(format!(
                "tracker {} UNKNOWN: {} (tra nguồn/học lại trước khi đi tiếp)",
                cur.id, cur.action_else
            )),
            StepState::Fail => Some(format!(
                "tracker {} FAIL: {} (ghi nguyên nhân + kiến thức học lại bằng record-fail trước khi chạy lại)",
                cur.id, cur.action_else
            )),
            StepState::Known => None,
        };
        steps.push(PlanStep {
            tracker_id: cur.id.clone(),
            state,
        });
        if stop.is_some() {
            return Ok((steps, stop));
        }
        if cur.next == "done" || cur.next.is_empty() {
            return Ok((steps, None));
        }
        match by_id.get(cur.next.as_str()) {
            Some(next) => cur = next,
            None => return Err(format!("tracker {}: next '{}' not in network", cur.id, cur.next)),
        }
    }
}

fn load_network(path: &Path) -> Result<Network, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("invalid network JSON {}: {e}", path.display()))
}

fn print_verdict(extra: serde_json::Value, problems: &[String]) -> ExitCode {
    let mut result = serde_json::json!({
        "verdict": if problems.is_empty() { "PASS" } else { "BLOCK" },
        "problems": problems,
    });
    if let (Some(obj), Some(extra_obj)) = (result.as_object_mut(), extra.as_object()) {
        for (k, v) in extra_obj {
            obj.insert(k.clone(), v.clone());
        }
    }
    outln!("{}", serde_json::to_string_pretty(&result).unwrap());
    if problems.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    }
}

fn cmd_init(topic: String, team: String, tool: String, out: PathBuf) -> ExitCode {
    if let Err(e) = fs::create_dir_all(&out) {
        eprintln!("cannot create {}: {e}", out.display());
        return ExitCode::from(2);
    }
    let trackers = ROOTS
        .iter()
        .enumerate()
        .map(|(i, (id, question))| Tracker {
            id: id.to_string(),
            question: question.to_string(),
            criteria: "TODO tiêu chí đo được phân known/unknown/fail".into(),
            action_then: "TODO thao tác công cụ khi đạt".into(),
            action_else: "TODO thao tác khi chưa đạt / tra nguồn / hỏi".into(),
            verifier: "TODO bằng chứng thật chứng minh trạng thái đổi đúng".into(),
            fallback: "TODO đường bị cấm và đường thay thế khi fail".into(),
            next: ROOTS.get(i + 1).map(|r| r.0.to_string()).unwrap_or_else(|| "done".into()),
            source_refs: Vec::new(),
            evidence_images: vec!["TODO hình ảnh thật của trạng thái tracker đo".into()],
            proof_level: 0,
            error_probability: None,
            fail_history: Vec::new(),
            children: Vec::new(),
            confidence: None,
            field_confidence: std::collections::BTreeMap::new(),
            trigger_cues: vec!["TODO dấu hiệu tình huống kích hoạt tracker này khi làm việc thật".into()],
            application_log: Vec::new(),
        })
        .collect();
    let network = Network {
        topic,
        team,
        tool,
        sources: Vec::new(),
        trackers,
        first_real_task: FirstRealTask::default(),
        episodes: Vec::new(),
        banned_paths: Vec::new(),
        ban_ledger: Vec::new(),
        watchdog: WatchdogConfig::default(),
    };
    let path = out.join("network.json");
    match serde_json::to_string_pretty(&network).map(|s| fs::write(&path, s)) {
        Ok(Ok(())) => {
            outln!("created {}", path.display());
            outln!(
                "fill sources + trackers (incl. evidence_images + proof_level) from real teaching sources, then run: master-any-tool check --network {}",
                path.display()
            );
            ExitCode::SUCCESS
        }
        Ok(Err(e)) => {
            eprintln!("cannot write {}: {e}", path.display());
            ExitCode::from(2)
        }
        Err(e) => {
            eprintln!("cannot serialize network: {e}");
            ExitCode::from(2)
        }
    }
}

fn cmd_check(path: &Path) -> ExitCode {
    let network = match load_network(path) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let problems = validate(&network);
    let composite = network
        .trackers
        .iter()
        .filter(|t| !t.children.is_empty())
        .count();
    // Combinatorial bloom: each composite's outcomes multiply over its
    // descendant components (2^n verdict combinations, capped display).
    let bloom: u64 = network
        .trackers
        .iter()
        .filter(|t| !t.children.is_empty())
        .map(|t| 1u64.checked_shl(descendants(&network, &t.id).len().min(62) as u32).unwrap_or(u64::MAX))
        .sum();
    print_verdict(
        serde_json::json!({
            "topic": network.topic,
            "tool": network.tool,
            "trackers": network.trackers.len(),
            "sources": network.sources.len(),
            "composite_trackers": composite,
            "composite_depth": composite_depth(&network),
            "outcome_combinations": bloom,
            "active_bans": active_bans(&network, now_epoch()).len(),
            "watchdog_stall_threshold_secs": network.watchdog.stall_threshold_secs,
        }),
        &problems,
    )
}

fn cmd_co_check(path: &Path, input_path: &Path, require_all: bool) -> ExitCode {
    let network = match load_network(path) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let input: CoCheckInput = match fs::read_to_string(input_path)
        .map_err(|e| format!("cannot read {}: {e}", input_path.display()))
        .and_then(|text| {
            serde_json::from_str(&text)
                .map_err(|e| format!("invalid co-check JSON {}: {e}", input_path.display()))
        }) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let problems = co_check(&network, &input, require_all);
    print_verdict(
        serde_json::json!({
            "input": input.input,
            "components": input.results.len(),
            "trackers_total": network.trackers.len(),
        }),
        &problems,
    )
}

fn cmd_record_fail(path: &Path, tracker_id: &str, cause: &str, relearned: &str) -> ExitCode {
    if is_blank_or_todo(cause) || is_blank_or_todo(relearned) {
        eprintln!("record-fail requires non-empty --cause and --relearned (kiểm chứng chéo)");
        return ExitCode::from(2);
    }
    let mut network = match load_network(path) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let Some(tracker) = network.trackers.iter_mut().find(|t| t.id == tracker_id) else {
        eprintln!("tracker '{tracker_id}' not in network");
        return ExitCode::from(2);
    };
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_default();
    tracker.fail_history.push(FailRecord {
        at,
        cause: cause.to_string(),
        relearned: relearned.to_string(),
    });
    let fails = tracker.fail_count();
    let error_probability = tracker.effective_error_probability();
    match serde_json::to_string_pretty(&network).map(|s| fs::write(path, s)) {
        Ok(Ok(())) => {
            outln!(
                "recorded fail for tracker {tracker_id}: fail_count={fails} error_probability={error_probability:.2}"
            );
            ExitCode::SUCCESS
        }
        Ok(Err(e)) => {
            eprintln!("cannot write {}: {e}", path.display());
            ExitCode::from(2)
        }
        Err(e) => {
            eprintln!("cannot serialize network: {e}");
            ExitCode::from(2)
        }
    }
}

fn cmd_reverify(path: &Path, second_check: &[String]) -> ExitCode {
    let network = match load_network(path) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let second_checked: HashSet<String> = second_check.iter().cloned().collect();
    for tracker in &network.trackers {
        outln!(
            "[{}] proof_level={} fails={} error_probability={:.2} confidence={:.2} children={} needs_second_check={}",
            tracker.id,
            tracker.proof_level,
            tracker.fail_count(),
            tracker.effective_error_probability(),
            tracker.effective_confidence(),
            tracker.children.len(),
            tracker.needs_second_check()
        );
    }
    let problems = reverify(&network, &second_checked);
    print_verdict(
        serde_json::json!({ "trackers": network.trackers.len() }),
        &problems,
    )
}

fn cmd_plan(path: &Path, request: &str, state_args: &[String]) -> ExitCode {
    let network = match load_network(path) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    // Plan is the execution path, not the learned gate: structural defects
    // block, while first-task verdict / evidence images / proof level are
    // reported as warnings (the `check` gate owns those).
    let (blocking, warnings): (Vec<String>, Vec<String>) = validate(&network)
        .into_iter()
        .partition(|p| {
            !(p.contains("first_real_task")
                || p.contains("evidence_images")
                || p.contains("proof_level 0"))
        });
    if !blocking.is_empty() {
        outln!("BLOCK: network incomplete, fill theory trackers before executing");
        for problem in &blocking {
            outln!("- {problem}");
        }
        return ExitCode::from(2);
    }
    let mut states: HashMap<String, StepState> = HashMap::new();
    for arg in state_args {
        let Some((id, value)) = arg.split_once('=') else {
            eprintln!("--state must be <tracker>=known|unknown|fail, got '{arg}'");
            return ExitCode::from(2);
        };
        let state = match value.to_lowercase().as_str() {
            "known" => StepState::Known,
            "unknown" => StepState::Unknown,
            "fail" => StepState::Fail,
            other => {
                eprintln!("--state value '{other}' must be known, unknown or fail");
                return ExitCode::from(2);
            }
        };
        if !network.trackers.iter().any(|t| t.id == id) {
            eprintln!("--state tracker '{id}' not in network");
            return ExitCode::from(2);
        }
        states.insert(id.to_string(), state);
    }
    let (steps, stop) = match traverse(&network, &states) {
        Ok(r) => r,
        Err(e) => {
            outln!("BLOCK: {e}");
            return ExitCode::from(2);
        }
    };
    let by_id: HashMap<&str, &Tracker> =
        network.trackers.iter().map(|t| (t.id.as_str(), t)).collect();
    outln!("Request: {request}");
    outln!("Topic: {} | Tool: {}", network.topic, network.tool);
    for (i, step) in steps.iter().enumerate() {
        let tracker = by_id[step.tracker_id.as_str()];
        let state_label = match step.state {
            StepState::Known => "known",
            StepState::Unknown => "unknown",
            StepState::Fail => "fail",
        };
        outln!(
            "{}. [{}] ({}) {}",
            i + 1,
            tracker.id,
            state_label,
            tracker.question
        );
        outln!("   criteria: {}", tracker.criteria);
        match step.state {
            StepState::Known => outln!("   then: {}", tracker.action_then),
            _ => outln!("   else: {}", tracker.action_else),
        }
        outln!("   verifier: {}", tracker.verifier);
        outln!("   fallback: {}", tracker.fallback);
        if !tracker.evidence_images.is_empty() {
            outln!("   evidence_images: {}", tracker.evidence_images.join("; "));
        }
        outln!(
            "   proof_level: {} error_probability: {:.2} confidence: {:.2}",
            tracker.proof_level,
            tracker.effective_error_probability(),
            tracker.effective_confidence()
        );
        if !tracker.children.is_empty() {
            outln!(
                "   composite children: {} (descendants: {})",
                tracker.children.join(", "),
                descendants(&network, &tracker.id).join(", ")
            );
        }
    }
    if !network.banned_paths.is_empty() {
        outln!("Banned paths: {}", network.banned_paths.join("; "));
    }
    for ban in active_bans(&network, now_epoch()) {
        outln!(
            "Active ban (durable ledger): {} — {}",
            ban.path, ban.reason
        );
    }
    outln!(
        "Watchdog: hard fail after {}s without measurable progress",
        network.watchdog.stall_threshold_secs
    );
    if !warnings.is_empty() {
        outln!(
            "Warnings (check gate owns these, {} total; first: {})",
            warnings.len(),
            warnings[0]
        );
    }
    match stop {
        Some(reason) => {
            outln!("STOP: {reason}");
            ExitCode::from(2)
        }
        None => ExitCode::SUCCESS,
    }
}

fn save_network(path: &Path, network: &Network) -> Result<(), String> {
    serde_json::to_string_pretty(network)
        .map_err(|e| format!("cannot serialize network: {e}"))
        .and_then(|s| {
            fs::write(path, s).map_err(|e| format!("cannot write {}: {e}", path.display()))
        })
}

fn cmd_ban(
    path: &Path,
    banned_path: &str,
    reason: &str,
    tracker: Option<String>,
    ttl_secs: Option<u64>,
    now: Option<u64>,
) -> ExitCode {
    if is_blank_or_todo(banned_path) || is_blank_or_todo(reason) {
        eprintln!("ban requires non-empty --path and --reason (sổ ban bền)");
        return ExitCode::from(2);
    }
    let mut network = match load_network(path) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if let Some(id) = &tracker {
        if !network.trackers.iter().any(|t| &t.id == id) {
            eprintln!("tracker '{id}' not in network");
            return ExitCode::from(2);
        }
    }
    let banned_at = now.unwrap_or_else(now_epoch);
    network.ban_ledger.push(BanRecord {
        path: banned_path.to_string(),
        tracker: tracker.unwrap_or_default(),
        reason: reason.to_string(),
        banned_at,
        expires_at: ttl_secs.map(|ttl| banned_at + ttl),
    });
    match save_network(path, &network) {
        Ok(()) => {
            outln!(
                "banned '{}' in durable ledger ({} entries, persisted in {})",
                banned_path,
                network.ban_ledger.len(),
                path.display()
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

fn cmd_bans(path: &Path, now: Option<u64>) -> ExitCode {
    let network = match load_network(path) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let now = now.unwrap_or_else(now_epoch);
    let mut active = 0;
    for ban in &network.ban_ledger {
        let state = if ban.is_active(now) {
            active += 1;
            "ACTIVE"
        } else {
            "expired"
        };
        outln!(
            "[{state}] {} tracker={} banned_at={} expires_at={} reason={}",
            ban.path,
            if ban.tracker.is_empty() { "-" } else { &ban.tracker },
            ban.banned_at,
            ban.expires_at
                .map(|e| e.to_string())
                .unwrap_or_else(|| "never".into()),
            ban.reason
        );
    }
    outln!(
        "ban ledger: {} entries, {active} active (durable across runs)",
        network.ban_ledger.len()
    );
    ExitCode::SUCCESS
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RouteKind {
    Search,
    Extract,
    Classify,
    Transform,
    Execute,
    Verify,
    Reason,
}

impl RouteKind {
    fn parse(value: &str) -> Result<Self, String> {
        match value.to_ascii_lowercase().as_str() {
            "search" => Ok(Self::Search),
            "extract" => Ok(Self::Extract),
            "classify" => Ok(Self::Classify),
            "transform" => Ok(Self::Transform),
            "execute" => Ok(Self::Execute),
            "verify" => Ok(Self::Verify),
            "reason" => Ok(Self::Reason),
            _ => Err(format!(
                "kind '{value}' invalid; use search|extract|classify|transform|execute|verify|reason"
            )),
        }
    }

    fn is_light(self) -> bool {
        matches!(self, Self::Search | Self::Extract | Self::Classify)
    }

    fn base_score(self) -> u16 {
        match self {
            Self::Search | Self::Extract | Self::Classify => 0,
            Self::Transform | Self::Execute => 2,
            Self::Verify => 3,
            Self::Reason => 4,
        }
    }
}

#[derive(Debug, Clone)]
struct RouteInput {
    task: String,
    kind: RouteKind,
    ambiguity: u8,
    novelty: u8,
    consequence: u8,
    conflict: u8,
    budget_tokens: u64,
}

#[derive(Debug, Serialize)]
struct RouteDecision {
    task: String,
    tier: &'static str,
    model_role: &'static str,
    score: u16,
    budget_share_percent: u64,
    max_input_tokens: u64,
    max_output_tokens: u64,
    receives: Vec<&'static str>,
    allowed: Vec<&'static str>,
    forbidden: Vec<&'static str>,
    returns: Vec<&'static str>,
    escalate_when: Vec<&'static str>,
    deescalate_when: Vec<&'static str>,
    stop_when: &'static str,
}

fn route_task(input: &RouteInput) -> Result<RouteDecision, String> {
    for (name, value) in [
        ("ambiguity", input.ambiguity),
        ("novelty", input.novelty),
        ("consequence", input.consequence),
        ("conflict", input.conflict),
    ] {
        if value > 3 {
            return Err(format!("{name}={value} out of range; use 0..=3"));
        }
    }
    if input.budget_tokens < 3_000 {
        return Err("budget_tokens below 3000; split the learning round or raise the budget".into());
    }

    let score = input.kind.base_score()
        + u16::from(input.ambiguity)
        + u16::from(input.novelty)
        + u16::from(input.consequence)
        + u16::from(input.conflict) * 2;

    // Hard routing rules beat the score. Finding/extracting evidence is
    // light work even in a novel field; it only stops being light when the
    // subtask itself carries a consequential decision or conflicting
    // evidence that must be judged.
    let tier = if input.kind.is_light() && input.consequence <= 1 && input.conflict <= 1 {
        "scout"
    } else if (input.consequence == 3
        && (matches!(input.kind, RouteKind::Reason | RouteKind::Verify)
            || input.ambiguity >= 2
            || input.conflict >= 2))
        || (input.conflict >= 2 && matches!(input.kind, RouteKind::Reason | RouteKind::Verify))
        || (u16::from(input.ambiguity) + u16::from(input.novelty) >= 5
            && matches!(
                input.kind,
                RouteKind::Reason | RouteKind::Verify | RouteKind::Transform
            ))
        || score >= 11
    {
        "deep"
    } else if score >= 4 || !input.kind.is_light() {
        "standard"
    } else {
        "scout"
    };

    let (model_role, share, input_cap, output_cap) = match tier {
        "scout" => ("scout-light: cheapest fast model or search/tool only", 55, 12_000, 1_500),
        "standard" => ("builder-standard: balanced model", 25, 32_000, 4_000),
        _ => ("reasoner-deep: strongest reasoning model", 20, 48_000, 6_000),
    };
    let share_total = input.budget_tokens * share / 100;
    let capped_total = share_total.min(input_cap + output_cap);
    let max_output_tokens = (capped_total * 15 / 100).min(output_cap).max(300);
    let max_input_tokens = capped_total.saturating_sub(max_output_tokens).min(input_cap);

    let (receives, allowed, forbidden, returns, stop_when) = match tier {
        "scout" => (
            vec!["one narrow question", "known-memory summary", "source constraints"],
            vec![
                "search, fetch, extract, classify, dedupe, inventory",
                "quote only the relevant excerpt and attach source/evidence ids",
            ],
            vec![
                "final judgement, architecture, criteria invention",
                "reading the full chat history or raw corpus end to end",
            ],
            vec![
                "evidence packet: source, excerpt, evidence id, confidence",
                "unknowns and conflicts, without resolving them",
            ],
            "two independent primary sources agree, or every unknown/conflict is listed",
        ),
        "standard" => (
            vec!["scout evidence packet", "locked criteria and template", "target artifact"],
            vec![
                "turn evidence into tracker candidates, routine code or drafts",
                "run tools/tests and repair mechanical failures",
            ],
            vec![
                "changing locked criteria or resolving source conflicts alone",
                "re-searching evidence already present in the packet",
            ],
            vec![
                "candidate artifact or tracker set",
                "test/verifier evidence and remaining unknowns",
            ],
            "candidate passes mechanical checks, or one precise unknown remains",
        ),
        _ => (
            vec![
                "compact evidence packet, not raw corpus",
                "the exact unknown/conflict/decision to judge",
                "locked criteria, consequence and fallback options",
            ],
            vec![
                "define criteria, resolve conflicts, root-cause and final judgement",
                "write the checklist that sends execution back to scout/standard",
            ],
            vec![
                "bulk search, extraction, formatting or routine execution",
                "carrying the whole learning history in context",
            ],
            vec![
                "decision with measurable criteria and fallback",
                "bounded checklist for scout/standard execution",
            ],
            "decision, criteria, verifier and fallback are explicit",
        ),
    };

    Ok(RouteDecision {
        task: input.task.clone(),
        tier,
        model_role,
        score,
        budget_share_percent: share,
        max_input_tokens,
        max_output_tokens,
        receives,
        allowed,
        forbidden,
        returns,
        escalate_when: vec![
            "confidence below 0.80",
            "primary sources conflict",
            "the subtask starts deciding criteria, architecture or irreversible action",
            "two attempts produce no measurable progress",
        ],
        deescalate_when: vec![
            "deep reasoning has produced a checklist: execution returns to scout/standard",
            "the remaining work is search, extraction, formatting or routine tool use",
        ],
        stop_when,
    })
}

fn cmd_route(input: RouteInput) -> ExitCode {
    match route_task(&input) {
        Ok(decision) => {
            outln!(
                "{}",
                serde_json::to_string_pretty(&decision).unwrap_or_else(|_| "{}".into())
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

fn cmd_watchdog(path: &Path, since_progress_secs: u64, threshold: Option<u64>) -> ExitCode {
    let network = match load_network(path) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let problems = watchdog_check(&network, since_progress_secs, threshold);
    print_verdict(
        serde_json::json!({
            "since_progress_secs": since_progress_secs,
            "stall_threshold_secs": threshold.unwrap_or(network.watchdog.stall_threshold_secs),
        }),
        &problems,
    )
}

/// Vận dụng lại (apply): match a live situation against every tracker's
/// trigger cues. Returns activated trackers with the cues that fired.
/// Matching is cue-phrase containment or shared significant words, so a
/// situation described in plain words still wakes the right knowledge.
fn activated_trackers<'a>(network: &'a Network, situation: &str) -> Vec<(&'a Tracker, Vec<String>)> {
    let sit = situation.to_lowercase();
    let sit_words: HashSet<&str> = sit
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 3)
        .collect();
    let mut out = Vec::new();
    for tracker in &network.trackers {
        let mut fired = Vec::new();
        for cue in &tracker.trigger_cues {
            if is_blank_or_todo(cue) {
                continue;
            }
            let cue_l = cue.to_lowercase();
            let cue_words: Vec<&str> = cue_l
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| w.chars().count() >= 3)
                .collect();
            let shared = cue_words.iter().filter(|w| sit_words.contains(**w)).count();
            if sit.contains(&cue_l) || (!cue_words.is_empty() && shared * 2 >= cue_words.len()) {
                fired.push(cue.clone());
            }
        }
        if !fired.is_empty() {
            out.push((tracker, fired));
        }
    }
    out
}

fn cmd_apply(path: &Path, situation: &str) -> ExitCode {
    let network = match load_network(path) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let activated = activated_trackers(&network, situation);
    if activated.is_empty() {
        outln!("APPLY: no tracker fired for this situation.");
        outln!("Unknown is valid: research the source, add a tracker with trigger_cues, or ask the one question only the user can decide. Do not guess.");
        return ExitCode::from(2);
    }
    outln!("APPLY: {} tracker(s) fired — judge right/wrong from learned criteria BEFORE acting:", activated.len());
    for (tracker, fired) in &activated {
        outln!("[{}] cues fired: {}", tracker.id, fired.join("; "));
        outln!("  question: {}", tracker.question);
        outln!("  criteria: {}", tracker.criteria);
        outln!("  if right: {}", tracker.action_then);
        outln!("  if wrong: {}", tracker.action_else);
        outln!("  verifier: {}", tracker.verifier);
        outln!("  then: sweep the whole surface for same-kind errors, and log it with record-application.");
    }
    ExitCode::SUCCESS
}

fn cmd_record_application(
    path: &Path,
    tracker_id: &str,
    situation: &str,
    decision: &str,
    evidence: &str,
    verdict: &str,
    sibling_sweep: &str,
) -> ExitCode {
    for (name, value) in [
        ("situation", situation),
        ("decision", decision),
        ("evidence", evidence),
        ("sibling-sweep", sibling_sweep),
    ] {
        if is_blank_or_todo(value) {
            eprintln!("record-application requires non-empty --{name} (vận dụng lại + rà lỗi cùng loại)");
            return ExitCode::from(2);
        }
    }
    let verdict_up = verdict.to_uppercase();
    if verdict_up != "PASS" && verdict_up != "FAIL" {
        eprintln!("--verdict must be PASS or FAIL");
        return ExitCode::from(2);
    }
    let mut network = match load_network(path) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let Some(tracker) = network.trackers.iter_mut().find(|t| t.id == tracker_id) else {
        eprintln!("tracker '{tracker_id}' not in network");
        return ExitCode::from(2);
    };
    tracker.application_log.push(ApplicationRecord {
        at: now_epoch().to_string(),
        situation: situation.to_string(),
        decision: decision.to_string(),
        evidence: evidence.to_string(),
        verdict: verdict_up.clone(),
        sibling_sweep: sibling_sweep.to_string(),
    });
    // A PASS application on real work is what earns proof 2; repeated
    // PASS applications earn proof 3. Reading alone never raises proof.
    let pass_apps = tracker
        .application_log
        .iter()
        .filter(|a| a.verdict.eq_ignore_ascii_case("PASS"))
        .count();
    if verdict_up == "PASS" {
        tracker.proof_level = tracker.proof_level.max(if pass_apps >= 3 { 3 } else { 2 });
    }
    let proof = tracker.proof_level;
    match serde_json::to_string_pretty(&network).map(|s| fs::write(path, s)) {
        Ok(Ok(())) => {
            outln!("recorded application for tracker {tracker_id}: verdict={verdict_up} pass_applications={pass_apps} proof_level={proof}");
            if verdict_up == "FAIL" {
                outln!("FAIL application: record-fail with root cause + relearned knowledge before retrying (fail thì học lại).");
            }
            ExitCode::SUCCESS
        }
        Ok(Err(e)) => {
            eprintln!("cannot write {}: {e}", path.display());
            ExitCode::from(2)
        }
        Err(e) => {
            eprintln!("cannot serialize network: {e}");
            ExitCode::from(2)
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Init { topic, team, tool, out } => cmd_init(topic, team, tool, out),
        Command::Check { network } => cmd_check(&network),
        Command::CoCheck {
            network,
            input,
            require_all,
        } => cmd_co_check(&network, &input, require_all),
        Command::RecordFail {
            network,
            tracker,
            cause,
            relearned,
        } => cmd_record_fail(&network, &tracker, &cause, &relearned),
        Command::Reverify {
            network,
            second_check,
        } => cmd_reverify(&network, &second_check),
        Command::Plan {
            network,
            request,
            state,
        } => cmd_plan(&network, &request, &state),
        Command::Ban {
            network,
            path,
            reason,
            tracker,
            ttl_secs,
            now,
        } => cmd_ban(&network, &path, &reason, tracker, ttl_secs, now),
        Command::Bans { network, now } => cmd_bans(&network, now),
        Command::Watchdog {
            network,
            since_progress_secs,
            threshold_secs,
        } => cmd_watchdog(&network, since_progress_secs, threshold_secs),
        Command::Apply { network, situation } => cmd_apply(&network, &situation),
        Command::RecordApplication {
            network,
            tracker,
            situation,
            decision,
            evidence,
            verdict,
            sibling_sweep,
        } => cmd_record_application(
            &network,
            &tracker,
            &situation,
            &decision,
            &evidence,
            &verdict,
            &sibling_sweep,
        ),
        Command::Route {
            task,
            kind,
            ambiguity,
            novelty,
            consequence,
            conflict,
            budget_tokens,
        } => match RouteKind::parse(&kind) {
            Ok(kind) => cmd_route(RouteInput {
                task,
                kind,
                ambiguity,
                novelty,
                consequence,
                conflict,
                budget_tokens,
            }),
            Err(e) => {
                eprintln!("{e}");
                ExitCode::from(2)
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tracker(id: &str, next: &str) -> Tracker {
        Tracker {
            id: id.into(),
            question: "q?".into(),
            criteria: "đo được >= 1".into(),
            action_then: "then".into(),
            action_else: "else".into(),
            verifier: "ảnh thật".into(),
            fallback: "cấm đường cũ".into(),
            next: next.into(),
            source_refs: vec!["nguồn".into()],
            evidence_images: vec!["evidence/frame.png".into()],
            proof_level: 2,
            error_probability: None,
            fail_history: Vec::new(),
            children: Vec::new(),
            confidence: None,
            field_confidence: std::collections::BTreeMap::new(),
            trigger_cues: vec!["tình huống mẫu".into()],
            application_log: vec![ApplicationRecord {
                at: "1".into(),
                situation: "việc thật mẫu".into(),
                decision: "phán đúng theo tiêu chí".into(),
                evidence: "ảnh bằng chứng".into(),
                verdict: "PASS".into(),
                sibling_sweep: "rà toàn bề mặt, không lỗi cùng loại".into(),
            }],
        }
    }

    fn complete_network() -> Network {
        let trackers: Vec<Tracker> = ROOTS
            .iter()
            .enumerate()
            .map(|(i, (id, _))| {
                let next = ROOTS.get(i + 1).map(|r| r.0).unwrap_or("done");
                tracker(id, next)
            })
            .collect();
        Network {
            topic: "t".into(),
            team: "team".into(),
            tool: "tool".into(),
            sources: vec!["nguồn".into()],
            trackers,
            first_real_task: FirstRealTask {
                request: "việc thật".into(),
                evidence: "ảnh bằng chứng".into(),
                verdict: "PASS".into(),
            },
            episodes: Vec::new(),
            banned_paths: Vec::new(),
            ban_ledger: Vec::new(),
            watchdog: WatchdogConfig::default(),
        }
    }

    fn has(problems: &[String], needle: &str) -> bool {
        problems.iter().any(|p| p.contains(needle))
    }

    #[test]
    fn complete_network_passes() {
        assert!(validate(&complete_network()).is_empty());
    }

    #[test]
    fn missing_evidence_image_blocks() {
        let mut n = complete_network();
        n.trackers[0].evidence_images.clear();
        assert!(has(&validate(&n), "evidence_images"));
        n.trackers[0].evidence_images = vec!["TODO hình".into()];
        assert!(has(&validate(&n), "evidence_images"));
    }

    #[test]
    fn first_task_block_verdict_blocks() {
        let mut n = complete_network();
        n.first_real_task.verdict = "BLOCK".into();
        assert!(has(&validate(&n), "verdict is BLOCK"));
    }

    #[test]
    fn duplicate_id_and_cycle_block() {
        let mut n = complete_network();
        n.trackers[1].id = n.trackers[0].id.clone();
        assert!(has(&validate(&n), "duplicate tracker id"));
        let mut n = complete_network();
        let last = n.trackers.len() - 1;
        n.trackers[last].next = n.trackers[0].id.clone();
        assert!(has(&validate(&n), "cycle"));
    }

    #[test]
    fn proof_and_error_probability_ranges_block() {
        let mut n = complete_network();
        n.trackers[0].proof_level = 0;
        assert!(has(&validate(&n), "proof_level 0"));
        n.trackers[0].proof_level = 9;
        assert!(has(&validate(&n), "out of range"));
        n.trackers[0].proof_level = 2;
        n.trackers[0].error_probability = Some(1.5);
        assert!(has(&validate(&n), "error_probability"));
    }

    #[test]
    fn incomplete_fail_history_blocks() {
        let mut n = complete_network();
        n.trackers[0].fail_history.push(FailRecord {
            at: "1".into(),
            cause: String::new(),
            relearned: String::new(),
        });
        let problems = validate(&n);
        assert!(has(&problems, "missing cause"));
        assert!(has(&problems, "missing relearned"));
    }

    fn result(tracker: &str, verdict: &str) -> CoCheckResult {
        CoCheckResult {
            tracker: tracker.into(),
            verdict: verdict.into(),
            evidence: "ảnh thật".into(),
            cause: String::new(),
            relearned: String::new(),
            second_check: false,
            action: String::new(),
        }
    }

    #[test]
    fn co_check_all_pass_simultaneously() {
        let n = complete_network();
        let input = CoCheckInput {
            input: "input".into(),
            results: vec![result("goal_context", "PASS"), result("verification", "PASS")],
        };
        assert!(co_check(&n, &input, false).is_empty());
    }

    #[test]
    fn co_check_one_fail_blocks_all_without_compensation() {
        let n = complete_network();
        let mut fail = result("verification", "FAIL");
        fail.cause = "nguyên nhân gốc".into();
        fail.relearned = "kiến thức học lại".into();
        let input = CoCheckInput {
            input: "input".into(),
            results: vec![result("goal_context", "PASS"), fail],
        };
        let problems = co_check(&n, &input, false);
        assert!(has(&problems, "FAIL blocks the whole input"));
        assert!(!has(&problems, "without root cause"));
    }

    #[test]
    fn co_check_fail_without_cause_and_relearned_blocks() {
        let n = complete_network();
        let input = CoCheckInput {
            input: "input".into(),
            results: vec![result("verification", "FAIL")],
        };
        let problems = co_check(&n, &input, false);
        assert!(has(&problems, "without root cause"));
        assert!(has(&problems, "without relearned knowledge"));
    }

    #[test]
    fn co_check_unknown_and_require_all_block() {
        let n = complete_network();
        let input = CoCheckInput {
            input: "input".into(),
            results: vec![result("goal_context", "UNKNOWN")],
        };
        let problems = co_check(&n, &input, true);
        assert!(has(&problems, "UNKNOWN blocks"));
        assert!(has(&problems, "require-all"));
    }

    #[test]
    fn low_proof_tracker_needs_second_check() {
        let mut n = complete_network();
        n.trackers[0].proof_level = 1;
        let input = CoCheckInput {
            input: "input".into(),
            results: vec![result("goal_context", "PASS")],
        };
        assert!(has(&co_check(&n, &input, false), "second independent check"));
        let mut checked = result("goal_context", "PASS");
        checked.second_check = true;
        let input = CoCheckInput {
            input: "input".into(),
            results: vec![checked],
        };
        assert!(co_check(&n, &input, false).is_empty());
        // Reverify gate agrees.
        assert!(has(&reverify(&n, &HashSet::new()), "second independent check"));
        let done: HashSet<String> = ["goal_context".to_string()].into_iter().collect();
        assert!(reverify(&n, &done).is_empty());
    }

    #[test]
    fn error_probability_derived_from_proof_and_fails() {
        let mut t = tracker("x", "done");
        assert!((t.effective_error_probability() - 0.15).abs() < 1e-9);
        t.fail_history.push(FailRecord {
            at: "1".into(),
            cause: "c".into(),
            relearned: "r".into(),
        });
        t.fail_history.push(FailRecord {
            at: "2".into(),
            cause: "c".into(),
            relearned: "r".into(),
        });
        assert!((t.effective_error_probability() - 0.25).abs() < 1e-9);
        assert!(t.needs_second_check());
        t.error_probability = Some(0.01);
        assert!(!t.needs_second_check());
    }

    #[test]
    fn plan_traverses_graph_and_stops_on_unknown_or_fail() {
        let n = complete_network();
        let (steps, stop) = traverse(&n, &HashMap::new()).unwrap();
        assert_eq!(steps.len(), ROOTS.len());
        assert!(stop.is_none());

        let mut states = HashMap::new();
        states.insert("observe_state".to_string(), StepState::Unknown);
        let (steps, stop) = traverse(&n, &states).unwrap();
        assert_eq!(steps.len(), 3);
        assert!(stop.unwrap().contains("UNKNOWN"));

        let mut states = HashMap::new();
        states.insert("verification".to_string(), StepState::Fail);
        let (_, stop) = traverse(&n, &states).unwrap();
        assert!(stop.unwrap().contains("record-fail"));
    }

    #[test]
    fn plan_detects_cycle() {
        let mut n = complete_network();
        let last = n.trackers.len() - 1;
        n.trackers[last].next = n.trackers[0].id.clone();
        assert!(traverse(&n, &HashMap::new()).is_err());
    }

    #[test]
    fn composite_children_validated_and_nested_co_check() {
        let mut n = complete_network();
        // goal_context is a big tracker containing two components, one of
        // which itself contains a nested component.
        n.trackers[0].children = vec!["observe_state".into(), "verification".into()];
        n.trackers[2].children = vec!["domain_decision".into()];
        assert!(validate(&n).is_empty());
        assert_eq!(composite_depth(&n), 2);
        assert_eq!(descendants(&n, "goal_context").len(), 3);

        // Parent PASS alone does not substitute for nested components.
        let input = CoCheckInput {
            input: "i".into(),
            results: vec![result("goal_context", "PASS")],
        };
        let problems = co_check(&n, &input, false);
        assert!(has(&problems, "nested component observe_state"));
        assert!(has(&problems, "nested component domain_decision"));

        // All nested components PASS simultaneously = PASS.
        let input = CoCheckInput {
            input: "i".into(),
            results: vec![
                result("goal_context", "PASS"),
                result("observe_state", "PASS"),
                result("domain_decision", "PASS"),
                result("verification", "PASS"),
            ],
        };
        assert!(co_check(&n, &input, false).is_empty());

        // Unknown child, self child and composite cycle all BLOCK.
        n.trackers[0].children = vec!["khong_co".into()];
        assert!(has(&validate(&n), "composite child 'khong_co'"));
        n.trackers[0].children = vec!["goal_context".into()];
        assert!(has(&validate(&n), "composite child is itself"));
        n.trackers[0].children = vec!["observe_state".into()];
        n.trackers[2].children = vec!["goal_context".into()];
        assert!(has(&validate(&n), "composite cycle"));
    }

    #[test]
    fn field_confidence_caps_tracker_trust() {
        let mut n = complete_network();
        // Tracker proof 2, error 0.15 -> base confidence 0.85, trusted.
        assert!(!n.trackers[0].needs_second_check());
        // One weak field (verifier detector 0.62) caps the whole tracker.
        n.trackers[0]
            .field_confidence
            .insert("verifier".into(), 0.62);
        assert!((n.trackers[0].effective_confidence() - 0.62).abs() < 1e-9);
        assert!(n.trackers[0].needs_second_check());
        let input = CoCheckInput {
            input: "i".into(),
            results: vec![result("goal_context", "PASS")],
        };
        assert!(has(&co_check(&n, &input, false), "second independent check"));
        // Declared tracker confidence also caps; bad keys/ranges BLOCK.
        n.trackers[0].field_confidence.clear();
        n.trackers[0].confidence = Some(0.5);
        assert!(n.trackers[0].needs_second_check());
        n.trackers[0].confidence = Some(1.5);
        assert!(has(&validate(&n), "confidence 1.5 out of range"));
        n.trackers[0].confidence = None;
        n.trackers[0]
            .field_confidence
            .insert("truong_la".into(), 0.9);
        assert!(has(&validate(&n), "not a data field"));
    }

    #[test]
    fn watchdog_hard_fails_past_stall_threshold() {
        let n = complete_network();
        assert!(watchdog_check(&n, 599, None).is_empty());
        assert!(watchdog_check(&n, 600, None).is_empty());
        let problems = watchdog_check(&n, 601, None);
        assert!(has(&problems, "watchdog HARD FAIL"));
        // Network-configured threshold wins; explicit override wins more.
        let mut n = complete_network();
        n.watchdog.stall_threshold_secs = 60;
        assert!(has(&watchdog_check(&n, 61, None), "HARD FAIL"));
        assert!(watchdog_check(&n, 61, Some(3600)).is_empty());
        n.watchdog.stall_threshold_secs = 0;
        assert!(has(&validate(&n), "stall_threshold_secs"));
    }

    #[test]
    fn durable_ban_ledger_persists_and_blocks_action() {
        let mut n = complete_network();
        n.ban_ledger.push(BanRecord {
            path: "sinh-logo-tu-do".into(),
            tracker: "tool_execution".into(),
            reason: "sinh tự do sai logo chuẩn".into(),
            banned_at: 100,
            expires_at: None,
        });
        n.ban_ledger.push(BanRecord {
            path: "duong-cu".into(),
            tracker: String::new(),
            reason: "đã hết hạn".into(),
            banned_at: 100,
            expires_at: Some(200),
        });
        assert!(validate(&n).is_empty());
        // Survives a serialize/deserialize round-trip (across runs).
        let text = serde_json::to_string(&n).unwrap();
        let back: Network = serde_json::from_str(&text).unwrap();
        assert_eq!(back.ban_ledger.len(), 2);
        assert_eq!(active_bans(&back, 300).len(), 1);
        assert_eq!(active_bans(&back, 150).len(), 2);

        // Taking a banned action blocks co-check.
        let mut r = result("tool_execution", "PASS");
        r.action = "sinh-logo-tu-do".into();
        let input = CoCheckInput {
            input: "i".into(),
            results: vec![r],
        };
        assert!(has(&co_check(&n, &input, false), "durable ban ledger"));

        // Incomplete ledger entries BLOCK validation.
        n.ban_ledger[0].reason.clear();
        assert!(has(&validate(&n), "missing reason"));
        n.ban_ledger[0].reason = "x".into();
        n.ban_ledger[0].expires_at = Some(50);
        assert!(has(&validate(&n), "expires_at must be after"));
    }

    fn route(kind: RouteKind, ambiguity: u8, novelty: u8, consequence: u8, conflict: u8) -> RouteDecision {
        route_task(&RouteInput {
            task: "việc học".into(),
            kind,
            ambiguity,
            novelty,
            consequence,
            conflict,
            budget_tokens: 100_000,
        })
        .unwrap()
    }

    #[test]
    fn light_search_stays_scout_even_when_novel() {
        let d = route(RouteKind::Search, 1, 3, 1, 0);
        assert_eq!(d.tier, "scout");
        assert_eq!(d.budget_share_percent, 55);
        assert!(d.max_input_tokens <= 12_000);
        assert!(d.max_output_tokens <= 1_500);
    }

    #[test]
    fn transformation_uses_standard_not_deep() {
        let d = route(RouteKind::Transform, 1, 2, 1, 0);
        assert_eq!(d.tier, "standard");
        assert_eq!(d.budget_share_percent, 25);
    }

    #[test]
    fn conflict_and_consequence_reach_deep_with_small_budget_share() {
        let d = route(RouteKind::Reason, 2, 2, 3, 2);
        assert_eq!(d.tier, "deep");
        assert_eq!(d.budget_share_percent, 20);
        assert!(d.max_input_tokens + d.max_output_tokens <= 20_000);
        assert!(d.forbidden.iter().any(|x| x.contains("bulk search")));
    }

    #[test]
    fn route_rejects_out_of_range_scores_and_tiny_budget() {
        let bad_score = RouteInput {
            task: "x".into(),
            kind: RouteKind::Search,
            ambiguity: 4,
            novelty: 0,
            consequence: 0,
            conflict: 0,
            budget_tokens: 100_000,
        };
        assert!(route_task(&bad_score).is_err());
        let tiny_budget = RouteInput {
            budget_tokens: 1_000,
            ..bad_score.clone()
        };
        // Fix the score so the budget is the only defect.
        let tiny_budget = RouteInput {
            ambiguity: 0,
            ..tiny_budget
        };
        assert!(route_task(&tiny_budget).is_err());
        assert!(RouteKind::parse("research").is_err());
    }

    #[test]
    fn missing_trigger_cues_blocks_learned_tracker() {
        let mut n = complete_network();
        n.trackers[0].trigger_cues.clear();
        assert!(has(&validate(&n), "trigger_cues"));
    }

    #[test]
    fn proof_two_without_application_blocks() {
        let mut n = complete_network();
        n.trackers[0].application_log.clear();
        assert!(has(&validate(&n), "application_log"));
    }

    #[test]
    fn apply_fires_tracker_by_cue_words() {
        let mut n = complete_network();
        n.trackers[0].trigger_cues = vec!["nút cộng thêm nhãn".into()];
        let fired = activated_trackers(&n, "dấu cộng thêm nhãn đang rơi xuống dưới hàng");
        assert_eq!(fired.len(), 1);
        assert_eq!(fired[0].0.id, n.trackers[0].id);
        assert!(activated_trackers(&n, "thời tiết hôm nay").is_empty());
    }
}
