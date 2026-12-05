"""A24's verdict on a reading: bounds on each bad-frame share and the facts the reading rests on."""

from __future__ import annotations

LIMIT_PCT = 1.0


def judge(bounds: list[tuple[float, float]], facts: dict[str, bool]) -> dict:
    """Pass: every upper bound under the limit and every fact observed. Fail: a lower bound at the limit.
    Anything else is undecided: a frame not observed widens an upper bound only."""
    missing = [name for name, seen in facts.items() if not seen]
    if any(low >= LIMIT_PCT for low, _ in bounds):
        verdict = "fail"
    elif not missing and all(high < LIMIT_PCT for _, high in bounds):
        verdict = "pass"
    else:
        verdict = "undecided"
    return {"verdict": verdict, "facts_missing": missing}
