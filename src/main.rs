//! Master Any Tool gate: scaffold, validate, and traverse a tracker network.
//!
//! A learning request is only "learned" when theory from real sources has
//! been distilled into trackers with measurable criteria, tool actions,
//! verifiers and fallbacks, and the network has run on a first real task
//! with evidence.

use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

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
    /// Validate a network; incomplete theory/tool/verifier/first task = BLOCK
    Check {
        #[arg(long)]
        network: PathBuf,
    },
    /// Print the tracker path for a concrete request
    Plan {
        #[arg(long)]
        network: PathBuf,
        #[arg(long)]
        request: String,
    },
}

#[derive(Serialize, Deserialize, Default)]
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
}

#[derive(Serialize, Deserialize, Default)]
struct FirstRealTask {
    #[serde(default)]
    request: String,
    #[serde(default)]
    evidence: String,
    #[serde(default)]
    verdict: String,
}

#[derive(Serialize, Deserialize, Default)]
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
    };
    let path = out.join("network.json");
    match serde_json::to_string_pretty(&network).map(|s| fs::write(&path, s)) {
        Ok(Ok(())) => {
            println!("created {}", path.display());
            println!(
                "fill sources + trackers from real teaching sources, then run: master-any-tool check --network {}",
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

fn load_network(path: &Path) -> Result<Network, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("invalid network JSON {}: {e}", path.display()))
}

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
    let ids: HashSet<&str> = network.trackers.iter().map(|t| t.id.as_str()).collect();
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
        if !tracker.next.is_empty() && tracker.next != "done" && !ids.contains(tracker.next.as_str()) {
            problems.push(format!(
                "tracker {}: next '{}' not in network",
                tracker.id, tracker.next
            ));
        }
    }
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
    if !task.verdict.is_empty() && !matches!(task.verdict.to_uppercase().as_str(), "PASS" | "BLOCK") {
        problems.push("first_real_task verdict must be PASS or BLOCK".into());
    }
    problems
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
    let result = serde_json::json!({
        "topic": network.topic,
        "tool": network.tool,
        "trackers": network.trackers.len(),
        "sources": network.sources.len(),
        "verdict": if problems.is_empty() { "PASS" } else { "BLOCK" },
        "problems": problems,
    });
    println!("{}", serde_json::to_string_pretty(&result).unwrap());
    if problems.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    }
}

fn cmd_plan(path: &Path, request: &str) -> ExitCode {
    let network = match load_network(path) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let problems: Vec<String> = validate(&network)
        .into_iter()
        .filter(|p| !p.contains("first_real_task"))
        .collect();
    if !problems.is_empty() {
        println!("BLOCK: network incomplete, fill theory trackers before executing");
        for problem in &problems {
            println!("- {problem}");
        }
        return ExitCode::from(2);
    }
    println!("Request: {request}");
    println!("Topic: {} | Tool: {}", network.topic, network.tool);
    for (i, tracker) in network.trackers.iter().enumerate() {
        println!("{}. [{}] {}", i + 1, tracker.id, tracker.question);
        println!("   criteria: {}", tracker.criteria);
        println!("   then: {}", tracker.action_then);
        println!("   else: {}", tracker.action_else);
        println!("   verifier: {}", tracker.verifier);
        println!("   fallback: {}", tracker.fallback);
    }
    if !network.banned_paths.is_empty() {
        println!("Banned paths: {}", network.banned_paths.join("; "));
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Init { topic, team, tool, out } => cmd_init(topic, team, tool, out),
        Command::Check { network } => cmd_check(&network),
        Command::Plan { network, request } => cmd_plan(&network, &request),
    }
}
