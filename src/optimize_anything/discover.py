"""Tracked source inventory, conservative Python candidates, and file size analysis."""

import ast
from collections import Counter, defaultdict
import hashlib
import io
import re
import token
import tokenize
import tomllib

from .workspace import OptimizeError, tracked, within


SOURCE_EXTENSIONS = {
    ".py", ".pyi", ".js", ".jsx", ".ts", ".tsx", ".mjs", ".cjs", ".rs",
    ".go", ".java", ".kt", ".rb", ".php", ".c", ".h", ".cpp", ".cs",
    ".swift", ".lua", ".sh", ".html", ".css", ".json", ".yaml", ".yml", ".toml",
}
TEXT_EXTENSIONS = SOURCE_EXTENSIONS | {".txt", ".md", ".rst", ".ini", ".cfg", ".xml", ".vue", ".svelte", ".svg"}
DEP_NAME = re.compile(r"^[a-zA-Z0-9_.-]+")
WORD = re.compile(r"[A-Za-z_]\w*")
MAX_SOURCE = 2 * 1024 * 1024
DYNAMIC = {"eval", "exec", "getattr", "setattr", "delattr", "globals", "locals", "vars", "__getattr__"}


def protected(path):
    parts = [part.lower() for part in path.parts]
    name = parts[-1]
    return (
        any(part in {"test", "tests", "__tests__", "spec", "specs", ".github", "fixtures"} for part in parts)
        or name.startswith(("test_", "conftest.", "license", "copying", "notice", "readme"))
        or ".test." in name or ".spec." in name
        or path.stem.lower().endswith(("_test", "_spec"))
        or name in {"pyproject.toml", "package.json", "cargo.toml", "go.mod", "makefile", ".gitmodules", "__init__.py"}
    )


def read_python(path):
    data = path.read_bytes()
    encoding, _ = tokenize.detect_encoding(io.BytesIO(data).readline)
    text = data.decode(encoding)
    return text, encoding, ast.parse(text, filename=str(path))


def plain_value(node):
    if isinstance(node, ast.Constant):
        return True
    if isinstance(node, (ast.Tuple, ast.List, ast.Set)):
        return all(map(plain_value, node.elts))
    if isinstance(node, ast.Dict):
        return all(map(plain_value, node.keys)) and all(map(plain_value, node.values))
    return isinstance(node, ast.UnaryOp) and isinstance(node.op, (ast.UAdd, ast.USub)) and isinstance(node.operand, ast.Constant) and type(node.operand.value) in (int, float, complex)


def eligible(fn):
    if not isinstance(fn, (ast.FunctionDef, ast.AsyncFunctionDef)):
        return False
    if not fn.name.startswith("_") or fn.name.startswith("__") or fn.decorator_list or fn.returns or getattr(fn, "type_params", []):
        return False
    args = fn.args
    for arg in [*args.posonlyargs, *args.args, *args.kwonlyargs, args.vararg, args.kwarg]:
        if arg is not None and arg.annotation is not None:
            return False
    return all(value is None or plain_value(value) for value in [*args.defaults, *args.kw_defaults])


def audit(root):
    paths = tracked(root)
    counts = Counter()
    imports = set()
    modules = {}
    unread = []
    dynamic = False
    dependency_hints = []
    for rel in paths:
        path = root / rel
        if rel.suffix.lower() not in TEXT_EXTENSIONS:
            continue
        if path.is_symlink() or path.resolve() != path or not path.is_file():
            unread.append(str(rel))
            continue
        if path.stat().st_size > MAX_SOURCE:
            unread.append(str(rel))
            continue
        if rel.suffix.lower() in {".py", ".pyi"}:
            try:
                text, _, tree = read_python(path)
                tokens = list(tokenize.generate_tokens(io.StringIO(text).readline))
            except (SyntaxError, UnicodeError, tokenize.TokenError, ValueError):
                unread.append(str(rel))
                continue
            for piece in tokens:
                if piece.type == token.NAME:
                    counts[piece.string] += 1
                    dynamic |= piece.string in DYNAMIC
                elif piece.type in {token.STRING, token.COMMENT}:
                    counts.update(WORD.findall(piece.string))
            # Parsed nodes also see references inside f-string expressions on Python 3.11.
            for node in ast.walk(tree):
                if isinstance(node, ast.Name):
                    counts[node.id] += 1
                elif isinstance(node, ast.Attribute):
                    counts[node.attr] += 1
                elif isinstance(node, ast.Import):
                    imports.update(alias.name.split(".")[0] for alias in node.names)
                elif isinstance(node, ast.ImportFrom) and node.module and not node.level:
                    imports.add(node.module.split(".")[0])
            if rel.suffix.lower() == ".py" and not protected(rel):
                modules[rel] = tree
        else:
            try:
                counts.update(WORD.findall(path.read_text(encoding="utf-8")))
            except UnicodeError:
                unread.append(str(rel))
    if (root / "pyproject.toml").is_file() and not (root / "pyproject.toml").is_symlink():
        try:
            config = tomllib.loads((root / "pyproject.toml").read_text(encoding="utf-8"))
            normalized_imports = {name.lower() for name in imports}
            for requirement in config.get("project", {}).get("dependencies", []):
                match = DEP_NAME.match(requirement)
                if match and re.sub(r"[-.]+", "_", match[0].lower()) not in normalized_imports:
                    dependency_hints.append(requirement)
        except (ValueError, TypeError, AttributeError):
            unread.append("pyproject.toml")
    candidates = []
    for rel, tree in modules.items():
        for fn in tree.body:
            if eligible(fn) and counts[fn.name] == 1:
                candidates.append({
                    "id": f"{rel}::{fn.name}", "path": str(rel), "line": fn.lineno,
                    "lines": fn.end_lineno - fn.lineno + 1, "auto_eligible": not (unread or dynamic),
                })
    candidates.sort(key=lambda item: (-item["lines"], item["id"]))
    return {
        "tracked_files": len(paths), "private_functions": candidates,
        "dependency_review": sorted(set(dependency_hints)),
        "unparsed_or_oversize": sorted(set(unread)), "dynamic_python": dynamic,
    }


def remove_functions(root, ids, *, inventory=None):
    inventory = audit(root) if inventory is None else inventory
    available = {item["id"]: item for item in inventory["private_functions"] if item["auto_eligible"]}
    grouped = defaultdict(set)
    for item in ids:
        if item not in available:
            raise OptimizeError(f"Function is ineligible for automatic removal: {item}")
        candidate = available[item]
        grouped[candidate["path"]].add(item.rsplit("::", 1)[1])
    for rel, names in grouped.items():
        path = within(root, rel)
        text, encoding, tree = read_python(path)
        # AST offsets follow universal newlines, not every Unicode line separator.
        lines = io.StringIO(text, newline="").readlines()
        for node in reversed(tree.body):
            if eligible(node) and node.name in names:
                del lines[node.lineno - 1:node.end_lineno]
        result = "".join(lines)
        ast.parse(result, filename=str(path))
        path.write_bytes(result.encode(encoding))


def size_summary(root, target=".", *, git_only=False):
    """Hash only size buckets that can have duplicates."""
    supplied = root / target
    if supplied.is_symlink():
        raise OptimizeError(f"Size target is a symlink: {target}")
    start = within(root, target)
    if not start.exists():
        raise OptimizeError(f"Size target does not exist: {target}")
    if git_only:
        paths = [root / rel for rel in tracked(root)]
    else:
        paths = [start] if start.is_file() else start.rglob("*")
    sizes = []
    buckets = defaultdict(list)
    groups = defaultdict(int)
    for path in paths:
        if not (path == start or path.is_relative_to(start)) or ".git" in path.relative_to(root).parts:
            continue
        if any(part.is_symlink() for part in [path, *path.parents] if part != root and part.is_relative_to(root)):
            continue
        if not path.is_file():
            continue
        size = path.stat().st_size
        rel = str(path.relative_to(root))
        sizes.append((size, rel))
        groups[path.suffix.lower() or "(no extension)"] += size
        if size:
            buckets[size].append((path, rel))
    duplicates = []
    for size, entries in buckets.items():
        if len(entries) < 2:
            continue
        matches = defaultdict(list)
        for path, rel in entries:
            with path.open("rb") as handle:
                matches[hashlib.file_digest(handle, "sha256").hexdigest()].append(rel)
        for files in matches.values():
            if len(files) > 1:
                duplicates.append({"files": sorted(files), "potential_bytes": size * (len(files) - 1)})
    return {
        "target": target, "bytes": sum(size for size, _ in sizes), "files": len(sizes),
        "by_extension": dict(sorted(groups.items(), key=lambda item: (-item[1], item[0]))),
        "largest": [{"path": rel, "bytes": size} for size, rel in sorted(sizes, key=lambda item: (-item[0], item[1]))[:15]],
        "duplicates": sorted(duplicates, key=lambda item: (-item["potential_bytes"], item["files"])),
    }
