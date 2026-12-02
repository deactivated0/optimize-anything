"""Replay deterministic JSONL function calls in the selected checkout."""

import importlib
import json
import sys

from .verify import json_object, reject_constant
from .workspace import OptimizeError, within


def replay(root, target, cases_path):
    module, sep, name = target.partition(":")
    if not sep or not all(part.isidentifier() for part in module.split(".")) or not name.isidentifier():
        raise OptimizeError("Replay target must be written as module:function")
    cases_file = within(root, cases_path)
    if not cases_file.is_file():
        raise OptimizeError(f"Cases file does not exist: {cases_path}")

    sys.path.insert(0, str(root))
    try:
        function = getattr(importlib.import_module(module), name)
        if not callable(function):
            raise OptimizeError(f"Not a callable replay target: {target}")
        outcomes = []
        with cases_file.open(encoding="utf-8") as source:
            for line, text in enumerate(source, 1):
                if text.strip():
                    outcomes.append(run_case(function, line, text))
    except (ImportError, AttributeError) as exc:
        raise OptimizeError(f"Could not load {target}: {exc}") from exc
    finally:
        # The target may itself update sys.path.
        if str(root) in sys.path:
            sys.path.remove(str(root))

    if not outcomes:
        raise OptimizeError("Cases file contains no calls")
    return {"outcomes": outcomes}


def run_case(function, line, text):
    try:
        data = json.loads(text, object_pairs_hook=json_object, parse_constant=reject_constant)
    except ValueError as exc:
        raise OptimizeError(f"Invalid replay case on line {line}: {exc}") from exc
    if not isinstance(data, dict) or data.keys() - {"args", "kwargs"}:
        raise OptimizeError(f"Replay case on line {line} must contain only args and kwargs")
    args, kwargs = data.get("args", []), data.get("kwargs", {})
    if not isinstance(args, list) or not isinstance(kwargs, dict):
        raise OptimizeError(f"Replay case on line {line} needs an args array and a kwargs object")
    try:
        result = function(*args, **kwargs)
    except Exception as exc:
        return {"exception": f"{type(exc).__module__}.{type(exc).__qualname__}", "message": str(exc)}
    try:
        json.dumps(result, allow_nan=False)
    except (ValueError, TypeError) as exc:
        raise OptimizeError(f"Call on line {line} returned a non-JSON value: {exc}") from exc
    return {"return": result}
