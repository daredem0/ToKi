"""Compare two sets of ToKi benchmark reports on one controlled machine."""

import argparse
import json
from pathlib import Path
from statistics import median


def workload(report):
    result = report["result"]
    fields = (
        "mode", "os", "debug_assertions", "size", "adapter", "lighting",
        "warmup", "frame", "tick", "gated_frames", "state",
    )
    start = dict(result["start"])
    start.pop("revision", None)
    return (
        report.get("route_digest"),
        start,
        result["timing"]["samples"],
        [result.get(key) for key in fields],
    )


def summarize(reports):
    times = [r["result"]["timing"]["p95_ms"] for r in reports]
    return {
        "runs": len(times),
        "median_p95_ms": median(times),
        "range_ms": [min(times), max(times)],
    }


def compare(before, after):
    reports = before + after
    for report in reports:
        if (report.get("version"), report.get("command"), report.get("status")) != (
            1, "benchmark", "ok"
        ):
            raise ValueError("Expected successful ToKi v1 benchmark reports")
    result = {"conclusion": "inconclusive"}
    baseline = workload(before[0])
    if any(workload(r) != baseline for r in reports):
        return {**result, "reason": "Workload, final snapshot or environment changed"}
    a, b = summarize(before), summarize(after)
    delta = b["median_p95_ms"] - a["median_p95_ms"]
    result.update(before=a, after=b, delta_ms=delta)
    if a["median_p95_ms"]:
        result["delta_percent"] = 100 * delta / a["median_p95_ms"]
    if min(len(before), len(after)) < 5:
        result["reason"] = "Collect at least five runs per build"
    elif a["range_ms"][1] < b["range_ms"][0]:
        result["conclusion"] = "slower"
    elif b["range_ms"][1] < a["range_ms"][0]:
        result["conclusion"] = "faster"
    else:
        result["reason"] = "Run ranges overlap"
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--before", nargs="+", required=True, type=Path)
    parser.add_argument("--after", nargs="+", required=True, type=Path)
    args = parser.parse_args()

    def load(paths):
        return [json.loads(p.read_bytes()) for p in paths]

    try:
        print(json.dumps(compare(load(args.before), load(args.after)), indent=2))
    except (OSError, ValueError, KeyError, TypeError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
