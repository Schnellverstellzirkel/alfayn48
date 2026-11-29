"""Unified opaque-box E2E test runner for Alfayn-Omega (Python 3.12 stdlib only).

Usage:
  python3 tests/e2e/run_e2e.py --mode selfcheck [--json-report <path>]
  python3 tests/e2e/run_e2e.py --mode full [--tier 1|2|3|4|all] [--json-report <path>]
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import time
import unittest
from collections import Counter
from collections.abc import Iterable
from pathlib import Path
from typing import Iterator

_THIS_DIR = Path(__file__).resolve().parent
_REPO_ROOT = _THIS_DIR.parents[1]
if str(_REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(_REPO_ROOT))

from tests.e2e import target_discovery  # noqa: E402

TIER_THRESHOLDS = {
    1: 70,
    2: 70,
    3: 14,
    4: 7,
}
TOTAL_TIER_THRESHOLD = 161


def _iter_test_cases(suite: unittest.TestSuite) -> Iterator[unittest.TestCase]:
    for item in suite:
        if isinstance(item, unittest.TestSuite):
            yield from _iter_test_cases(item)
        else:
            yield item


def _discover_pattern(loader: unittest.TestLoader, pattern: str) -> list[unittest.TestCase]:
    suite = loader.discover(
        start_dir=str(_THIS_DIR),
        pattern=pattern,
        top_level_dir=str(_REPO_ROOT),
    )
    return list(_iter_test_cases(suite))


def _test_feature(tc: unittest.TestCase) -> str:
    method = getattr(tc, tc._testMethodName, None)
    if method is not None and hasattr(method, "FEATURE"):
        return str(getattr(method, "FEATURE"))
    if hasattr(tc, "FEATURE"):
        return str(getattr(tc, "FEATURE"))
    if method is not None and hasattr(method, "FEATURES"):
        feats = getattr(method, "FEATURES")
        if not isinstance(feats, (str, bytes)) and isinstance(feats, Iterable):
            return "x".join(str(x) for x in feats)
    if hasattr(tc, "FEATURES"):
        feats = getattr(tc, "FEATURES")
        if not isinstance(feats, (str, bytes)) and isinstance(feats, Iterable):
            return "x".join(str(x) for x in feats)
    return "unassigned"


_CANON_FEATURES = tuple(f"F{i}" for i in range(1, 15))
_FEATURE_TOKEN_RE = re.compile(r"F(?:1[0-4]|[1-9])(?!\d)")


def _extract_canonical_features(tc: unittest.TestCase) -> tuple[str, ...]:
    method = getattr(tc, tc._testMethodName, None)
    raw_feats = None
    if method is not None and hasattr(method, "FEATURES"):
        raw_feats = getattr(method, "FEATURES")
    elif hasattr(tc, "FEATURES"):
        raw_feats = getattr(tc, "FEATURES")

    if raw_feats is not None and not isinstance(raw_feats, (str, bytes)) and isinstance(raw_feats, Iterable):
        out: list[str] = []
        for item in raw_feats:
            s = str(item).strip()
            if not s:
                continue
            matches = _FEATURE_TOKEN_RE.findall(s.upper())
            if matches:
                out.extend(matches)
            else:
                out.append(s)
        if out:
            return tuple(dict.fromkeys(out))

    feat = _test_feature(tc)
    matches = _FEATURE_TOKEN_RE.findall(feat.upper())
    if matches:
        return tuple(dict.fromkeys(matches))
    return (feat,)


def _compute_discovered_by_feature(
    discovered_tiers: dict[int, list[unittest.TestCase]],
) -> dict[str, dict[str, int]]:
    disc_feat: dict[str, dict[str, int]] = {
        f: {"T1": 0, "T2": 0, "T3": 0, "T4": 0, "total": 0}
        for f in _CANON_FEATURES
    }
    for tier_num, cases in discovered_tiers.items():
        tkey = f"T{tier_num}"
        for tc in cases:
            for feat in _extract_canonical_features(tc):
                if feat not in disc_feat:
                    disc_feat[feat] = {"T1": 0, "T2": 0, "T3": 0, "T4": 0, "total": 0}
                disc_feat[feat][tkey] += 1
                disc_feat[feat]["total"] += 1
    return disc_feat


def _discover_tier_tests(
    loader: unittest.TestLoader,
    *,
    filter_sub: str | None = None,
) -> dict[int, list[unittest.TestCase]]:
    by_tier: dict[int, list[unittest.TestCase]] = {1: [], 2: [], 3: [], 4: []}
    for tier in (1, 2, 3, 4):
        cases = _discover_pattern(loader, f"test_t{tier}_*.py")
        if filter_sub:
            cases = [c for c in cases if filter_sub in c.id()]
        by_tier[tier] = cases
    return by_tier


def _check_tier_thresholds(counts: dict[int, int]) -> list[str]:
    errors: list[str] = []
    for tier, min_req in TIER_THRESHOLDS.items():
        got = counts.get(tier, 0)
        if got < min_req:
            errors.append(f"Tier {tier} count {got} < required {min_req}")
    total = sum(counts.values())
    if total < TOTAL_TIER_THRESHOLD:
        errors.append(f"Total Tier 1-4 count {total} < required {TOTAL_TIER_THRESHOLD}")
    return errors


class _TrackingResult(unittest.TextTestResult):
    def __init__(self, stream, descriptions, verbosity, tier_label: str) -> None:
        super().__init__(stream, descriptions, verbosity)
        self.tier_label = tier_label
        self.outcomes: list[dict[str, str]] = []

    def addSuccess(self, test: unittest.TestCase) -> None:
        super().addSuccess(test)
        self.outcomes.append(
            {"id": test.id(), "status": "passed", "feature": _test_feature(test)}
        )

    def addFailure(self, test: unittest.TestCase, err) -> None:
        super().addFailure(test, err)
        self.outcomes.append(
            {"id": test.id(), "status": "failed", "feature": _test_feature(test)}
        )

    def addError(self, test: unittest.TestCase, err) -> None:
        super().addError(test, err)
        self.outcomes.append(
            {"id": test.id(), "status": "error", "feature": _test_feature(test)}
        )

    def addSkip(self, test: unittest.TestCase, reason: str) -> None:
        super().addSkip(test, reason)
        self.outcomes.append(
            {"id": test.id(), "status": "skipped", "feature": _test_feature(test), "reason": reason}
        )


def _run_cases(
    cases: list[unittest.TestCase],
    *,
    verbosity: int,
    label: str,
) -> tuple[bool, dict]:
    suite = unittest.TestSuite(cases)

    def _result_factory(stream, descriptions, verb):
        return _TrackingResult(stream, descriptions, verb, label)

    runner = unittest.TextTestRunner(
        stream=sys.stdout,
        verbosity=verbosity,
        resultclass=_result_factory,
    )
    t0 = time.monotonic()
    res: _TrackingResult = runner.run(suite)  # type: ignore[assignment]
    elapsed = time.monotonic() - t0

    feature_counts: dict[str, Counter] = {}
    for item in res.outcomes:
        feat = item["feature"]
        if feat not in feature_counts:
            feature_counts[feat] = Counter()
        feature_counts[feat][item["status"]] += 1

    summary = {
        "tests_run": res.testsRun,
        "passed": len([o for o in res.outcomes if o["status"] == "passed"]),
        "failures": len(res.failures),
        "errors": len(res.errors),
        "skipped": len(res.skipped),
        "elapsed_sec": round(elapsed, 4),
        "was_successful": res.wasSuccessful(),
        "by_feature": {k: dict(v) for k, v in sorted(feature_counts.items())},
        "failed_ids": [t.id() for t, _ in res.failures] + [t.id() for t, _ in res.errors],
    }
    return res.wasSuccessful(), summary


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Alfayn-Omega Opaque-Box E2E Test Runner")
    parser.add_argument(
        "--mode",
        choices=("selfcheck", "full"),
        default="selfcheck",
        help="selfcheck runs harness/oracle/codec self-tests (CPU-only); full runs Tier 1-4 E2E suites.",
    )
    parser.add_argument(
        "--tier",
        choices=("1", "2", "3", "4", "all"),
        default="all",
        help="Tier filter for full mode (or discovery reporting).",
    )
    parser.add_argument(
        "--json-report",
        type=Path,
        default=None,
        help="Optional path to write machine-readable JSON test summary.",
    )
    parser.add_argument(
        "--verbosity",
        type=int,
        choices=(0, 1, 2),
        default=1,
        help="unittest verbosity level.",
    )
    parser.add_argument(
        "--require-tier-counts",
        action="store_true",
        help="Fail if discovered Tier 1-4 counts fall below TEST_INFRA.md thresholds (70/70/14/7, total>=161).",
    )
    parser.add_argument(
        "--filter",
        dest="filter_sub",
        default=None,
        help="Optional substring filter on unittest test IDs.",
    )
    args = parser.parse_args(argv)

    loader = unittest.TestLoader()
    discovered_tiers = _discover_tier_tests(loader, filter_sub=args.filter_sub)
    discovered_counts = {t: len(cases) for t, cases in discovered_tiers.items()}
    discovered_by_feature = _compute_discovered_by_feature(discovered_tiers)
    threshold_errors = (
        _check_tier_thresholds(discovered_counts) if args.require_tier_counts else []
    )

    tgt_report = target_discovery.discover_targets(probe_torch=(args.mode == "full"))
    missing_targets = target_discovery.missing_full_targets(
        tgt_report, tier=args.tier, probe_torch=(args.mode == "full")
    )

    report: dict = {
        "mode": args.mode,
        "tier": args.tier,
        "discovered_tier_counts": {f"T{t}": c for t, c in discovered_counts.items()},
        "discovered_tier_total": sum(discovered_counts.values()),
        "discovered_by_feature": discovered_by_feature,
        "threshold_errors": threshold_errors,
        "missing_full_targets": missing_targets,
        "targets": tgt_report.to_dict(),
        "passed": False,
    }

    exit_code = 0

    if args.mode == "selfcheck":
        selfcheck_cases = _discover_pattern(loader, "test_harness_selfcheck.py")
        if args.filter_sub:
            selfcheck_cases = [c for c in selfcheck_cases if args.filter_sub in c.id()]
        if not selfcheck_cases:
            print("ERROR: No selfcheck tests found in tests/e2e/test_harness_selfcheck.py", file=sys.stderr)
            exit_code = 1
        else:
            ok, sc_summary = _run_cases(
                selfcheck_cases, verbosity=args.verbosity, label="selfcheck"
            )
            report["selfcheck"] = sc_summary
            if not ok or sc_summary["skipped"] > 0:
                exit_code = 1
        if threshold_errors:
            for err in threshold_errors:
                print(f"THRESHOLD ERROR: {err}", file=sys.stderr)
            exit_code = 1
        report["passed"] = exit_code == 0

    else:  # --mode full
        if missing_targets:
            print("ERROR: Missing required targets for --mode full:", file=sys.stderr)
            for item in missing_targets:
                print(f"  - {item}", file=sys.stderr)
            exit_code = 1

        if threshold_errors:
            for err in threshold_errors:
                print(f"THRESHOLD ERROR: {err}", file=sys.stderr)
            exit_code = 1

        selected_tiers = (1, 2, 3, 4) if args.tier == "all" else (int(args.tier),)
        selected_cases: list[unittest.TestCase] = []
        for t in selected_tiers:
            selected_cases.extend(discovered_tiers[t])

        if not selected_cases:
            print(
                f"ERROR: 0 E2E tier tests discovered for --tier {args.tier}",
                file=sys.stderr,
            )
            exit_code = 1
        elif not missing_targets and not threshold_errors:
            ok, full_summary = _run_cases(
                selected_cases, verbosity=args.verbosity, label=f"full-tier-{args.tier}"
            )
            report["full"] = full_summary
            if not ok or full_summary["skipped"] > 0:
                exit_code = 1

        report["passed"] = exit_code == 0

    if args.json_report is not None:
        args.json_report.parent.mkdir(parents=True, exist_ok=True)
        args.json_report.write_text(json.dumps(report, indent=2), encoding="utf-8")

    return exit_code


if __name__ == "__main__":
    raise SystemExit(main())
