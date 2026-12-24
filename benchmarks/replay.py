"""Calculate paired weighted-token reductions. Only numeric usage is needed."""
import json
from pathlib import Path
import sys


def bill(row):
    fresh, cached, output, turns = (row[k] for k in ("fresh", "cached", "output", "turns"))
    if not all(type(x) is int and x >= 0 for x in (fresh, cached, output, turns)):
        raise ValueError("invalid counts")
    if not turns or not fresh + cached:
        raise ValueError("incomplete run")
    value = 10 * fresh + cached + 50 * output
    if value != row.get("bill10", value):
        raise ValueError("reported total differs")
    return value


def report(data):
    for provider in ("agy", "codex"):
        totals = [0, 0]
        for task in "ABC":
            pair = [bill(data[provider + "763" + arm + task]) for arm in ("Std", "")]
            totals = [x + y for x, y in zip(totals, pair)]
            print(provider, task, "standard", pair[0]/10, "csx", pair[1]/10)
        print(f"{provider} weighted savings {100*(1-totals[1]/totals[0]):.2f}%")


if __name__ == "__main__":
    path = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).with_name("usage.json")
    report(json.loads(path.read_text()))
