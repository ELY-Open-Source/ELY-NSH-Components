//! `scan`: the crate's components as JSON for `tools/manifest/manifest.py`.
//! `check`: acceptance #2 (composition) and #3 (structural similarity) over `manifest.json` and the crate.

mod composition;
mod modules;
mod similarity;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{Value, json};
use syn::visit::Visit;

const LAST_BASE: u32 = 360;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

fn relative(path: &Path, root: &Path) -> String {
    let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    path.strip_prefix(root)
        .unwrap_or(&path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// The `base::` names a file uses (`crate::base::x`, `base::x` after `use crate::base`), and the `module::name` pairs it imports from the style layer (`super::m::x`, `crate::style::m::x`).
#[derive(Default)]
struct BaseNames(BTreeSet<String>, BTreeSet<String>);

impl<'a> Visit<'a> for BaseNames {
    fn visit_path(&mut self, path: &'a syn::Path) {
        let segments: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let at = match segments.first().map(String::as_str) {
            Some("crate") if segments.get(1).is_some_and(|s| s == "base") => 2,
            Some("base") => 1,
            _ => usize::MAX,
        };
        if let Some(name) = segments.get(at) {
            self.0.insert(name.clone());
        }
        syn::visit::visit_path(self, path);
    }

    fn visit_item_mod(&mut self, m: &'a syn::ItemMod) {
        if !modules::is_test_only(&m.attrs) {
            syn::visit::visit_item_mod(self, m);
        }
    }

    fn visit_item_use(&mut self, u: &'a syn::ItemUse) {
        let mut names = Vec::new();
        uses(&u.tree, String::new(), &mut names);
        for full in names {
            if let Some(rest) = full.strip_prefix("crate::base::") {
                self.0
                    .insert(rest.split("::").next().unwrap_or(rest).to_owned());
            } else if full.starts_with("super::") || full.starts_with("crate::style::") {
                let tail: Vec<&str> = full.rsplitn(3, "::").take(2).collect();
                if let [name, module] = tail[..] {
                    self.1.insert(format!("{module}::{name}"));
                }
            }
        }
    }
}

fn uses(tree: &syn::UseTree, prefix: String, out: &mut Vec<String>) {
    match tree {
        syn::UseTree::Path(p) => uses(&p.tree, format!("{prefix}{}::", p.ident), out),
        syn::UseTree::Group(g) => g.items.iter().for_each(|t| uses(t, prefix.clone(), out)),
        syn::UseTree::Name(n) => out.push(format!("{prefix}{}", n.ident)),
        syn::UseTree::Rename(r) => out.push(format!("{prefix}{}", r.ident)),
        syn::UseTree::Glob(_) => out.push(format!("{prefix}*")),
    }
}

/// The single-name functions a component's own body calls (`stat_card()`), for components built in the same file.
struct Calls<'n> {
    name: &'n str,
    inside: bool,
    found: BTreeSet<String>,
}

impl<'a> Visit<'a> for Calls<'_> {
    fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
        let outer = self.inside;
        self.inside = outer || f.sig.ident == self.name;
        syn::visit::visit_item_fn(self, f);
        self.inside = outer;
    }

    fn visit_expr_call(&mut self, call: &'a syn::ExprCall) {
        if let syn::Expr::Path(p) = &*call.func
            && self.inside
            && p.path.segments.len() == 1
        {
            self.found.insert(p.path.segments[0].ident.to_string());
        }
        syn::visit::visit_expr_call(self, call);
    }
}

fn scan(root: &Path) -> Result<Value, String> {
    let sources = modules::sources(&root.join("crates/ely-nsh/src/lib.rs"))?;
    let components = modules::components(&sources)?;
    let entries: Vec<Value> = components
        .iter()
        .map(|c| {
            let mut names = BaseNames::default();
            names.visit_file(&sources[c.file].file);
            let mut calls = Calls {
                name: &c.name,
                inside: false,
                found: BTreeSet::new(),
            };
            calls.visit_file(&sources[c.file].file);
            json!({
                "name": c.name,
                "source": relative(&sources[c.file].path, root),
                "alias_of": c.alias_of,
                "base": names.0,
                "style": names.1,
                "calls": calls.found,
            })
        })
        .collect();
    Ok(Value::Array(entries))
}

fn check(root: &Path) -> Result<bool, String> {
    let sources = modules::sources(&root.join("crates/ely-nsh/src/lib.rs"))?;
    let components = modules::components(&sources)?;
    let text = std::fs::read_to_string(root.join("manifest.json"))
        .map_err(|e| format!("manifest.json: {e}"))?;
    let manifest: Vec<Value> =
        serde_json::from_str(&text).map_err(|e| format!("manifest.json: {e}"))?;
    let id_of = |name: &str| {
        manifest
            .iter()
            .find(|m| m["name"] == name)
            .and_then(|m| m["id"].as_str()?.parse::<u32>().ok())
    };
    let mut passed = true;

    let mut composites = 0;
    for c in components.iter().filter(|c| c.alias_of.is_none()) {
        let id = id_of(&c.name)
            .ok_or_else(|| format!("{} is not in manifest.json: run manifest.py build", c.name))?;
        if id <= LAST_BASE {
            continue;
        }
        composites += 1;
        for (line, what) in composition::violations(&sources[c.file].file) {
            eprintln!(
                "checks: #2 FAIL {} ({}:{line}): {what}",
                c.name,
                relative(&sources[c.file].path, root)
            );
            passed = false;
        }
    }
    if passed {
        eprintln!("checks: #2 PASS {composites} composites name only base components");
    }

    let mut named = Vec::new();
    for c in components.iter().filter(|c| c.alias_of.is_none()) {
        let tokens = similarity::render_tokens(&sources[c.file].file, &c.name)
            .ok_or_else(|| format!("{}: no top-level function of that name", c.name))?;
        named.push((c.name.clone(), tokens));
    }
    let count = named.len();
    let pairs = similarity::similar_pairs(&similarity::units(named));
    for (a, b, r) in &pairs {
        eprintln!(
            "checks: #3 FAIL {a} and {b} overlap {:.1}%: merge into one component's Variants",
            r * 100.0
        );
    }
    if pairs.is_empty() {
        eprintln!(
            "checks: #3 PASS {count} components, no pair over {:.0}%",
            similarity::LIMIT * 100.0
        );
    }
    Ok(passed && pairs.is_empty())
}

/// The stack syn's recursive parser gets: the crate's registry is one method chain of every component, deeper than a main thread's 1 MB.
const STACK: usize = 256 * 1024 * 1024;

fn main() -> ExitCode {
    std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(run)
        .expect("checker thread")
        .join()
        .expect("checker thread panicked")
}

fn run() -> ExitCode {
    let root = root();
    let command = std::env::args().nth(1).unwrap_or_default();
    let result = match command.as_str() {
        "scan" => scan(&root).map(|v| {
            println!("{}", serde_json::to_string_pretty(&v).expect("JSON"));
            true
        }),
        "check" => check(&root),
        _ => Err("usage: ely-checks scan | check".into()),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("checks: {e}");
            ExitCode::from(2)
        }
    }
}
