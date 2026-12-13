#!/usr/bin/env python3
"""Learn Everything gate: scaffold, validate, and traverse a tracker network.

A learning request is only "learned" when theory from real sources has been
distilled into trackers with measurable criteria, tool actions, verifiers and
fallbacks, and the network has run on a first real task with evidence.
"""
import argparse
import json
import sys
from pathlib import Path

ROOTS = [
    ("goal_context", "Mục tiêu và ngữ cảnh dùng thật là gì?"),
    ("source_standard", "Nguồn/chuẩn khóa nào chi phối việc này?"),
    ("observe_state", "Trạng thái thật hiện tại quan sát được là gì?"),
    ("domain_decision", "Quyết định chuyên môn theo lý thuyết là gì?"),
    ("tool_execution", "Thao tác công cụ cụ thể nào thực thi quyết định?"),
    ("verification", "Bằng chứng nào chứng minh kết quả đạt?"),
    ("failure_fallback", "Fail thì cấm đường nào, chuyển đường nào?"),
    ("episode", "Đường đã proof nào lưu lại cho lần sau?"),
]

TRACKER_FIELDS = [
    "question", "criteria", "action_then", "action_else",
    "verifier", "fallback", "next", "source_refs",
]


def cmd_init(args):
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    network = {
        "topic": args.topic,
        "team": args.team,
        "tool": args.tool,
        "sources": [],
        "trackers": [
            {
                "id": root_id,
                "question": question,
                "criteria": "TODO tiêu chí đo được phân known/unknown/fail",
                "action_then": "TODO thao tác công cụ khi đạt",
                "action_else": "TODO thao tác khi chưa đạt / tra nguồn / hỏi",
                "verifier": "TODO bằng chứng thật chứng minh trạng thái đổi đúng",
                "fallback": "TODO đường bị cấm và đường thay thế khi fail",
                "next": ROOTS[i + 1][0] if i + 1 < len(ROOTS) else "done",
                "source_refs": [],
            }
            for i, (root_id, question) in enumerate(ROOTS)
        ],
        "first_real_task": {"request": "", "evidence": "", "verdict": ""},
        "episodes": [],
        "banned_paths": [],
    }
    path = out / "network.json"
    path.write_text(json.dumps(network, ensure_ascii=False, indent=2), encoding="utf-8")
    print(f"created {path}")
    print("fill sources + trackers from real teaching sources, then run: learn.py check --network", path)
    return 0


def load_network(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def validate(network):
    problems = []
    if not network.get("topic"):
        problems.append("missing topic")
    if not network.get("tool"):
        problems.append("missing tool")
    sources = network.get("sources") or []
    if not sources:
        problems.append("no teaching sources recorded")
    trackers = network.get("trackers") or []
    if len(trackers) < len(ROOTS):
        problems.append(f"only {len(trackers)} trackers, need at least {len(ROOTS)} roots")
    ids = {t.get("id") for t in trackers}
    for tracker in trackers:
        tid = tracker.get("id", "?")
        for field in TRACKER_FIELDS:
            value = tracker.get(field)
            if value in (None, "", []):
                problems.append(f"tracker {tid}: missing {field}")
            elif isinstance(value, str) and value.startswith("TODO"):
                problems.append(f"tracker {tid}: {field} still TODO")
        nxt = tracker.get("next")
        if nxt and nxt != "done" and nxt not in ids:
            problems.append(f"tracker {tid}: next '{nxt}' not in network")
    task = network.get("first_real_task") or {}
    for field in ("request", "evidence", "verdict"):
        if not task.get(field):
            problems.append(f"first_real_task missing {field} (not learned until run on real work)")
    if task.get("verdict") and task["verdict"].upper() not in ("PASS", "BLOCK"):
        problems.append("first_real_task verdict must be PASS or BLOCK")
    return problems


def cmd_check(args):
    network = load_network(args.network)
    problems = validate(network)
    result = {
        "topic": network.get("topic"),
        "tool": network.get("tool"),
        "trackers": len(network.get("trackers") or []),
        "sources": len(network.get("sources") or []),
        "verdict": "BLOCK" if problems else "PASS",
        "problems": problems,
    }
    print(json.dumps(result, ensure_ascii=False, indent=2))
    return 2 if problems else 0


def cmd_plan(args):
    network = load_network(args.network)
    problems = [p for p in validate(network) if "first_real_task" not in p]
    if problems:
        print("BLOCK: network incomplete, fill theory trackers before executing")
        for problem in problems:
            print("-", problem)
        return 2
    print(f"Request: {args.request}")
    print(f"Topic: {network['topic']} | Tool: {network['tool']}")
    for i, tracker in enumerate(network["trackers"], 1):
        print(f"{i}. [{tracker['id']}] {tracker['question']}")
        print(f"   criteria: {tracker['criteria']}")
        print(f"   then: {tracker['action_then']}")
        print(f"   else: {tracker['action_else']}")
        print(f"   verifier: {tracker['verifier']}")
        print(f"   fallback: {tracker['fallback']}")
    if network.get("banned_paths"):
        print("Banned paths:", "; ".join(network["banned_paths"]))
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)

    p_init = sub.add_parser("init")
    p_init.add_argument("--topic", required=True)
    p_init.add_argument("--team", required=True)
    p_init.add_argument("--tool", required=True)
    p_init.add_argument("--out", required=True)
    p_init.set_defaults(func=cmd_init)

    p_check = sub.add_parser("check")
    p_check.add_argument("--network", required=True)
    p_check.set_defaults(func=cmd_check)

    p_plan = sub.add_parser("plan")
    p_plan.add_argument("--network", required=True)
    p_plan.add_argument("--request", required=True)
    p_plan.set_defaults(func=cmd_plan)

    args = parser.parse_args()
    sys.exit(args.func(args))


if __name__ == "__main__":
    main()
