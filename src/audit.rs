use crate::work::tracked;
use anyhow::{Context, Result, bail, ensure};
use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};
use tree_sitter::{Node, Parser};

const MAX_SOURCE_BYTES: u64 = 2 * 1024 * 1024;
const TEXT_EXTENSIONS: &[&str] = &[
    "c", "cpp", "cs", "css", "f", "f90", "go", "goose", "h", "hpp", "html", "ini", "java", "js",
    "json", "jsonl", "jsx", "kt", "lua", "md", "mjs", "cjs", "php", "py", "pyi", "rb", "rs", "rst",
    "sh", "sql", "svelte", "svg", "swift", "toml", "ts", "tsx", "txt", "vue", "xml", "yaml", "yml",
    "zig",
];

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
enum Language {
    Rust,
    Python,
}

#[derive(Serialize)]
pub struct Candidate {
    pub id: String,
    pub path: PathBuf,
    language: Language,
    line: usize,
    pub lines: usize,
    pub auto_eligible: bool,
    #[serde(skip)]
    name: String,
    #[serde(skip)]
    bytes: Range<usize>,
}

#[derive(Serialize)]
pub struct Inventory {
    tracked_files: usize,
    pub private_functions: Vec<Candidate>,
    dependency_review: Vec<String>,
    unparsed_or_oversize: Vec<PathBuf>,
    dynamic_python: bool,
}

fn is_protected(path: &Path) -> bool {
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    let stem = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    path.components().any(|part| {
        matches!(
            part.as_os_str()
                .to_str()
                .unwrap_or_default()
                .to_ascii_lowercase()
                .as_str(),
            "test"
                | "tests"
                | "__tests__"
                | "spec"
                | "specs"
                | ".github"
                | "fixtures"
                | "examples"
                | "benches"
        )
    }) || name.starts_with("test_")
        || name.contains(".test.")
        || name.contains(".spec.")
        || stem.ends_with("_test")
        || stem.ends_with("_spec")
        || ["__init__.py", "conftest.py", "build.rs"].contains(&name.as_str())
}

fn candidates(
    rel: &Path,
    source: &str,
    parser: &mut Parser,
    language: Language,
    imports: &mut HashSet<String>,
) -> Result<Option<Vec<Candidate>>> {
    let tree = parser
        .parse(source, None)
        .context("parser did not produce a tree")?;
    let root = tree.root_node();
    if root.has_error() {
        return Ok(None);
    }
    if matches!(language, Language::Python) {
        python_imports(root, source, imports);
    }
    let mut cursor = root.walk();
    let mut previous = None;
    let mut result = Vec::new();
    for item in root.named_children(&mut cursor) {
        let kind = previous.replace(item.kind());
        let expected = match language {
            Language::Rust => "function_item",
            Language::Python => "function_definition",
        };
        if item.kind() != expected || !simple_function(item, kind, language) {
            continue;
        }
        let Some(name) = item.child_by_field_name("name") else {
            continue;
        };
        let name = &source[name.byte_range()];
        let valid = match language {
            Language::Rust => name != "main" && !name.starts_with("r#"),
            Language::Python => name.starts_with('_') && !name.starts_with("__"),
        };
        if !valid || !name.is_ascii() {
            continue;
        }
        let range = item.byte_range();
        let start = source[..range.start].rfind('\n').map_or(0, |i| i + 1);
        let end = source[range.end..]
            .find('\n')
            .map_or(source.len(), |i| range.end + i + 1);
        if !source[start..range.start].trim().is_empty()
            || !source[range.end..end].trim().is_empty()
        {
            continue;
        }
        let lines = source[start..end].lines().count();
        result.push(Candidate {
            id: format!("{}::{name}", rel.display()),
            path: rel.into(),
            language,
            lines,
            line: item.start_position().row + 1,
            auto_eligible: false,
            name: name.into(),
            bytes: start..end,
        });
    }
    Ok(Some(result))
}

fn python_imports(root: Node<'_>, source: &str, imports: &mut HashSet<String>) {
    let mut cursor = root.walk();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        let mut names = Vec::new();
        match node.kind() {
            "import_statement" => {
                for child in node.named_children(&mut cursor) {
                    let target = if child.kind() == "aliased_import" {
                        child.child_by_field_name("name")
                    } else {
                        Some(child)
                    };
                    names.extend(target);
                }
            }
            "import_from_statement" => names.extend(
                node.child_by_field_name("module_name")
                    .filter(|node| node.kind() == "dotted_name"),
            ),
            _ => stack.extend(node.named_children(&mut cursor)),
        }
        for name in names {
            if let Some(top) = source[name.byte_range()].split('.').next() {
                imports.insert(top.to_ascii_lowercase());
            }
        }
    }
}

fn dependency_review(root: &Path, imports: &HashSet<String>) -> Result<Vec<String>> {
    let path = root.join("pyproject.toml");
    if !path.is_file() || path.is_symlink() || path.metadata()?.len() > MAX_SOURCE_BYTES {
        return Ok(Vec::new());
    }
    let source = fs::read_to_string(path)?;
    let config = source.parse::<toml::Table>()?;
    let Some(deps) = config
        .get("project")
        .and_then(|p| p.get("dependencies"))
        .and_then(toml::Value::as_array)
    else {
        return Ok(Vec::new());
    };
    let names = Regex::new(r"^[a-zA-Z0-9_.-]+")?;
    let mut hints = Vec::new();
    for entry in deps.iter().filter_map(toml::Value::as_str) {
        if let Some(name) = names.find(entry) {
            let name = name.as_str().to_ascii_lowercase().replace(['-', '.'], "_");
            if !imports.contains(&name) {
                hints.push(entry.to_owned());
            }
        }
    }
    hints.sort_unstable();
    hints.dedup();
    Ok(hints)
}

fn simple_function(item: Node<'_>, previous: Option<&str>, language: Language) -> bool {
    let mut cursor = item.walk();
    match language {
        Language::Rust => {
            !matches!(
                previous,
                Some("attribute_item" | "line_comment" | "block_comment")
            ) && !item.named_children(&mut cursor).any(|node| {
                matches!(
                    node.kind(),
                    "visibility_modifier" | "function_modifiers" | "attribute_item"
                )
            })
        }
        Language::Python => {
            if item.child_by_field_name("return_type").is_some()
                || item.child_by_field_name("type_parameters").is_some()
            {
                return false;
            }
            let Some(params) = item.child_by_field_name("parameters") else {
                return false;
            };
            let mut cursor = params.walk();
            // Removing a definition must not drop the evaluation of a default or annotation.
            !params.named_children(&mut cursor).any(|node| {
                matches!(
                    node.kind(),
                    "typed_parameter" | "typed_default_parameter" | "default_parameter"
                )
            })
        }
    }
}

pub fn scan(root: &Path) -> Result<Inventory> {
    let paths = tracked(root)?;
    let word = Regex::new(r"\b[A-Za-z_][A-Za-z0-9_]*\b")?;
    let mut python = Parser::new();
    let mut rust = Parser::new();
    python.set_language(&tree_sitter_python::LANGUAGE.into())?;
    rust.set_language(&tree_sitter_rust::LANGUAGE.into())?;
    let mut counts = HashMap::<String, u8>::new();
    let mut imports = HashSet::new();
    let mut rows = Vec::new();
    let mut unread = Vec::new();
    let mut dynamic_python = false;
    for rel in &paths {
        let ext = rel
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or_default();
        if !TEXT_EXTENSIONS.contains(&ext) {
            continue;
        }
        let path = root.join(rel);
        let data = (|| -> Result<_> {
            ensure!(
                path.canonicalize()? == path
                    && path.is_file()
                    && path.metadata()?.len() <= MAX_SOURCE_BYTES,
                "unsupported source"
            );
            Ok(fs::read_to_string(&path)?)
        })();
        let Ok(source) = data else {
            unread.push(rel.clone());
            continue;
        };
        for value in word.find_iter(&source) {
            let name = value.as_str();
            if ext == "py"
                && matches!(
                    name,
                    "eval"
                        | "exec"
                        | "getattr"
                        | "setattr"
                        | "delattr"
                        | "globals"
                        | "locals"
                        | "vars"
                        | "__getattr__"
                )
            {
                dynamic_python = true;
            }
            if let Some(count) = counts.get_mut(name) {
                *count = 2;
            } else {
                counts.insert(name.into(), 1);
            }
        }
        let (parser, language) = match ext {
            "rs" => (&mut rust, Language::Rust),
            "py" => (&mut python, Language::Python),
            _ => continue,
        };
        match candidates(rel, &source, parser, language, &mut imports)? {
            Some(mut items) if !is_protected(rel) => rows.append(&mut items),
            Some(_) => (),
            None => unread.push(rel.clone()),
        }
    }
    let dependency_review = dependency_review(root, &imports).unwrap_or_else(|_| {
        unread.push("pyproject.toml".into());
        Vec::new()
    });
    unread.sort_unstable();
    unread.dedup();
    rows.retain(|row| counts.get(&row.name) == Some(&1));
    for row in &mut rows {
        row.auto_eligible =
            unread.is_empty() && !(matches!(row.language, Language::Python) && dynamic_python);
    }
    rows.sort_by(|a, b| b.lines.cmp(&a.lines).then_with(|| a.id.cmp(&b.id)));
    Ok(Inventory {
        tracked_files: paths.len(),
        private_functions: rows,
        dependency_review,
        unparsed_or_oversize: unread,
        dynamic_python,
    })
}

pub fn remove(root: &Path, selected: &[&Candidate]) -> Result<BTreeSet<PathBuf>> {
    let mut by_file = BTreeMap::<_, Vec<_>>::new();
    for item in selected {
        ensure!(item.auto_eligible, "candidate is ineligible: {}", item.id);
        by_file
            .entry(item.path.clone())
            .or_default()
            .push(item.bytes.clone());
    }
    let mut changed = BTreeSet::new();
    for (file, mut ranges) in by_file {
        let mut data = fs::read_to_string(root.join(&file))?;
        ranges.sort_unstable_by_key(|range| std::cmp::Reverse(range.start));
        for range in ranges {
            if data.get(range.clone()).is_none() {
                bail!("invalid range in {}", file.display());
            }
            data.replace_range(range, "");
        }
        fs::write(root.join(&file), data)?;
        changed.insert(file);
    }
    Ok(changed)
}
