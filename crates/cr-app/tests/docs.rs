//! The code explains itself to whoever reads it (PL-016): every source
//! file of the repository opens with a header that says what it is for,
//! every public item of the Rust crates has a doc comment, and the map of
//! the code (`docs/code-map.md`) matches the sources (PL-015). The
//! standard is the Comments section of CONTRIBUTING.md; the files and
//! their headers are read as `scripts/code-map.py` reads them. The
//! maintenance guide keeps the sections its specification names.
//!
//! What a test cannot read is read by a person: that no comment repeats
//! its code or says what the code does not (PL-016 AC-4) is checked in
//! the review of each pull request, recorded in docs/dashboard/reviews.tsv.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The folders that hold code, as `scripts/code-map.py` lists them.
const FOLDERS: &[&str] = &[
    "crates",
    "macos",
    "scripts",
    "packaging",
    "addons/tools",
    "site",
];

/// The folders that hold no source of the project: build output and
/// packaging data.
const SKIP: &[&str] = &[
    "target",
    "graphify-out",
    "__pycache__",
    "node_modules",
    "Package",
];

/// Whether `path` is a source file: by its extension, or by its name for
/// the packaging recipes.
fn is_source(path: &Path) -> bool {
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    matches!(extension, "rs" | "swift" | "py" | "sh" | "ps1" | "js")
        || matches!(name, "PKGBUILD" | "corerules.spec")
}

/// Every source file under FOLDERS, with its text, sorted by path.
fn sources() -> Vec<(PathBuf, String)> {
    fn walk(dir: &Path, out: &mut Vec<(PathBuf, String)>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
            .map(|e| e.unwrap().path())
            .collect();
        entries.sort();
        for path in entries {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if SKIP.contains(&name) {
                continue;
            }
            if path.is_dir() {
                walk(&path, out);
            } else if is_source(&path) {
                out.push((path.clone(), std::fs::read_to_string(&path).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    for folder in FOLDERS {
        walk(&root().join(folder), &mut out);
    }
    assert!(out.len() > 300, "found only {} source files", out.len());
    out
}

/// The path of a source as the failures name it, from the root.
fn name(path: &Path) -> String {
    let root = root().canonicalize().unwrap();
    path.canonicalize()
        .unwrap()
        .strip_prefix(&root)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/")
}

/// Whether the file opens with a header comment, after the lines every
/// file may start with: the shebang, the licence and the PKGBUILD's
/// maintainer line. A header says what the file is for in the comment
/// form of its language: `//!` in Rust, `//` in Swift and JavaScript, a
/// docstring in Python, `#` in the shells and the packaging recipes.
fn has_header(path: &Path, text: &str) -> bool {
    let first = text.lines().map(str::trim).find(|l| {
        !l.is_empty()
            && !l.starts_with("#!")
            && !l.contains("SPDX-")
            && !l.starts_with("# Maintainer:")
    });
    let Some(first) = first else { return false };
    match path.extension().and_then(|e| e.to_str()) {
        Some("rs") => first.starts_with("//!"),
        Some("swift" | "js") => first.starts_with("//"),
        Some("py") => first.starts_with("\"\"\"") || first.starts_with("r\"\"\""),
        _ => first.starts_with('#'),
    }
}

/// Every source file opens with a header that says what it is for
/// (PL-016 AC-1, PL-016 AC-3).
#[test]
fn every_source_file_has_a_header() {
    let missing: Vec<String> = sources()
        .iter()
        .filter(|(path, text)| !has_header(path, text))
        .map(|(path, _)| name(path))
        .collect();
    assert!(
        missing.is_empty(),
        "{} source files open without a header comment that says what the file is for \
         (CONTRIBUTING.md, Comments):\n{}",
        missing.len(),
        missing.join("\n")
    );
}

/// The public items a line declares: `pub`, `pub(crate)`, `pub(super)` or
/// `pub(in …)`, then `fn`, `struct`, `enum`, `trait` or `type`. Constants
/// are left out: a table of constants is explained by its module's header
/// (PL-016 AC-2).
fn declares_public_item(line: &str) -> bool {
    let line = line.trim_start();
    let Some(rest) = line.strip_prefix("pub") else {
        return false;
    };
    let rest = match rest.strip_prefix('(') {
        Some(rest) => match rest.split_once(')') {
            Some((_, rest)) => rest,
            None => return false,
        },
        None => rest,
    };
    let rest = rest.trim_start();
    let rest = rest.strip_prefix("unsafe ").map_or(rest, str::trim_start);
    let rest = rest.strip_prefix("const ").map_or(rest, str::trim_start);
    ["fn ", "struct ", "enum ", "trait ", "type "]
        .iter()
        .any(|keyword| rest.starts_with(keyword))
}

/// How many braces a line opens, less those it closes.
fn braces(line: &str) -> i64 {
    line.matches('{').count() as i64 - line.matches('}').count() as i64
}

/// The public items of a Rust file that lack a doc comment, as
/// `line: declaration`. A module of unit tests (`#[cfg(test)] mod … {`)
/// is skipped to its end: its items are public to no caller. So is the
/// body of a `macro_rules!`: the items it declares are documented where
/// it is called, or inside it, and a text scan cannot tell which.
fn undocumented(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut depth_to_skip: Option<i64> = None;
    // Signed: a brace in a string or a char literal can take it below 0.
    let mut depth = 0i64;
    let mut cfg_test = false;
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if let Some(skip) = depth_to_skip {
            depth += braces(line);
            if depth < skip {
                depth_to_skip = None;
            }
            continue;
        }
        if trimmed == "#[cfg(test)]" {
            cfg_test = true;
            continue;
        }
        let opens_test_module = cfg_test && trimmed.starts_with("mod ") && trimmed.ends_with('{');
        if opens_test_module || trimmed.starts_with("macro_rules!") {
            depth_to_skip = Some(depth + 1);
            depth += 1;
            cfg_test = false;
            continue;
        }
        if !trimmed.starts_with("#[") {
            cfg_test = false;
        }
        depth += braces(line);
        if !declares_public_item(line) {
            continue;
        }
        let documented = lines[..i]
            .iter()
            .rev()
            .map(|l| l.trim())
            .find(|l| !l.starts_with("#["))
            .is_some_and(|l| l.starts_with("///") || l.starts_with("#[doc"));
        if !documented {
            out.push(format!("{}: {trimmed}", i + 1));
        }
    }
    out
}

/// Every public function, struct, enum, trait and type alias of the
/// crates has a doc comment (PL-016 AC-2, PL-016 AC-3). The sources of
/// the integration tests are left out: a test's name is its comment.
#[test]
fn every_public_item_has_a_doc_comment() {
    let mut missing = Vec::new();
    for (path, text) in sources() {
        let is_crate_source = path.extension().is_some_and(|e| e == "rs")
            && !path.components().any(|c| c.as_os_str() == "tests");
        if !is_crate_source {
            continue;
        }
        for item in undocumented(&text) {
            missing.push(format!("{}:{item}", name(&path)));
        }
    }
    assert!(
        missing.is_empty(),
        "{} public items lack a doc comment (CONTRIBUTING.md, Comments):\n{}",
        missing.len(),
        missing.join("\n")
    );
}

/// The headings a section of the maintenance guide must have, so that a
/// change does not drop a system or one of the usual changes.
const GUIDE_SECTIONS: &[(&str, &[&str])] = &[
    // PL-015 AC-1: each system, with what to install, build, run, test
    // and release.
    (
        "## Set up a machine",
        &["### Linux", "### Windows 11", "### macOS"],
    ),
    ("## Tests", &[]),
    ("## A release", &[]),
    // PL-015 AC-2: the usual changes.
    (
        "## The usual changes",
        &[
            "### A new action in the three apps",
            "### A new interface text, or a translation",
            "### A new field of a file format",
            "### A new section of the library",
            "### A change to a user database editor",
            "### The Community Add-ons Collection",
            "### The website and the dashboard",
        ],
    ),
];

/// `docs/maintenance.md` has a section for each system and for each of
/// the usual changes (PL-015 AC-1, PL-015 AC-2).
#[test]
fn the_maintenance_guide_keeps_its_sections() {
    let guide = std::fs::read_to_string(root().join("docs/maintenance.md")).unwrap();
    let headings: Vec<&str> = guide.lines().filter(|l| l.starts_with('#')).collect();
    let mut missing = Vec::new();
    for (section, subsections) in GUIDE_SECTIONS {
        for heading in std::iter::once(section).chain(subsections.iter()) {
            if !headings.contains(heading) {
                missing.push(*heading);
            }
        }
    }
    assert!(
        missing.is_empty(),
        "docs/maintenance.md lost these sections (docs/specs/PL-015-maintenance-documentation.md):\n{}",
        missing.join("\n")
    );
}

/// `docs/code-map.md` lists every source file with the first sentence of
/// its header (PL-015 AC-3, PL-015 AC-4, PL-015 AC-5): the script that
/// writes it says so in its `--check` mode.
#[test]
fn the_code_map_matches_the_sources() {
    let script = root().join("scripts/code-map.py");
    let output = ["python3", "python"]
        .iter()
        .find_map(|python| {
            Command::new(python)
                .arg(&script)
                .arg("--check")
                .output()
                .ok()
        })
        .expect("Python 3 is needed to check docs/code-map.md: python3 or python on the PATH");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_items_are_told_from_the_rest() {
        assert!(declares_public_item("pub fn open() {"));
        assert!(declares_public_item(
            "    pub(crate) fn find(&self) -> bool {"
        ));
        assert!(declares_public_item("pub(in crate::sheet) struct Skill {"));
        assert!(declares_public_item("pub unsafe fn raw() {"));
        assert!(declares_public_item("pub const fn len() -> usize {"));
        assert!(!declares_public_item("pub const NAME: &str = \"x\";"));
        assert!(!declares_public_item("pub mod inner;"));
        assert!(!declares_public_item("fn private() {}"));
        assert!(!declares_public_item("    // pub fn in a comment"));
    }

    #[test]
    fn test_modules_and_attributes_are_skipped() {
        let text = "/// Documented.\n#[derive(Debug)]\npub struct A;\npub fn b() {}\n\
                    #[cfg(test)]\nmod tests {\n    pub fn c() {}\n}\n\
                    macro_rules! m {\n    () => {\n        pub fn d() {}\n    };\n}\n";
        assert_eq!(undocumented(text), vec!["4: pub fn b() {}"]);
    }
}
