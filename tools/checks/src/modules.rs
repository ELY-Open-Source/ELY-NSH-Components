//! The crate's compiled module tree from `lib.rs`, without `#[cfg(test)]` items, and the components in it.

use std::path::{Path, PathBuf};

use proc_macro2::TokenTree;
use syn::{Attribute, File, Item, ItemMod};

/// A source file of the crate and its parsed items.
pub struct Source {
    pub path: PathBuf,
    pub file: File,
}

/// A `#[component]` function or an `alias!(Target, Variant, Name)` in a source file.
#[derive(Debug, Clone, PartialEq)]
pub struct Component {
    pub name: String,
    pub file: usize,
    pub alias_of: Option<String>,
}

pub fn is_test_only(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg") && {
            let tokens = a
                .meta
                .require_list()
                .map(|l| l.tokens.to_string())
                .unwrap_or_default();
            tokens
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .any(|w| w == "test")
                && !tokens.contains("not")
        }
    })
}

fn path_attr(attrs: &[Attribute]) -> Result<Option<String>, String> {
    let Some(a) = attrs.iter().find(|a| a.path().is_ident("path")) else {
        return Ok(None);
    };
    match &a
        .meta
        .require_name_value()
        .map_err(|e| e.to_string())?
        .value
    {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(s),
            ..
        }) => Ok(Some(s.value())),
        _ => Err("#[path] takes a string".into()),
    }
}

/// Every file the crate compiles outside tests, starting at `lib`.
pub fn sources(lib: &Path) -> Result<Vec<Source>, String> {
    let mut out = Vec::new();
    let dir = lib.parent().ok_or("lib.rs has no directory")?.to_path_buf();
    load(lib, &dir, &mut out)?;
    Ok(out)
}

fn load(path: &Path, module_dir: &Path, out: &mut Vec<Source>) -> Result<(), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let file = syn::parse_file(&text).map_err(|e| {
        let at = e.span().start();
        format!("{}:{}:{}: {e}", path.display(), at.line, at.column + 1)
    })?;
    let file_dir = path
        .parent()
        .ok_or("a source file has no directory")?
        .to_path_buf();
    let items = file.items.clone();
    out.push(Source {
        path: path.to_path_buf(),
        file,
    });
    walk(&items, &file_dir, module_dir, false, out)
}

fn walk(
    items: &[Item],
    file_dir: &Path,
    module_dir: &Path,
    inline: bool,
    out: &mut Vec<Source>,
) -> Result<(), String> {
    for item in items {
        let Item::Mod(m) = item else { continue };
        if is_test_only(&m.attrs) {
            continue;
        }
        let name = m.ident.to_string();
        match &m.content {
            Some((_, inner)) => {
                let dir = match path_attr(&m.attrs)? {
                    Some(p) => module_dir.join(p),
                    None => module_dir.join(&name),
                };
                walk(inner, file_dir, &dir, true, out)?;
            }
            None => {
                let (file, dir) = out_of_line(
                    m,
                    &name,
                    if inline { module_dir } else { file_dir },
                    module_dir,
                )?;
                load(&file, &dir, out)?;
            }
        }
    }
    Ok(())
}

/// The file of `mod name;` and the directory its own `mod` items resolve in (Rust 2018 rules): `#[path]` is
/// relative to `path_dir`, the file's directory outside inline modules and the module's inside them.
fn out_of_line(
    m: &ItemMod,
    name: &str,
    path_dir: &Path,
    module_dir: &Path,
) -> Result<(PathBuf, PathBuf), String> {
    if let Some(p) = path_attr(&m.attrs)? {
        let file = path_dir.join(&p);
        let dir = file
            .parent()
            .ok_or("#[path] file has no directory")?
            .to_path_buf();
        return Ok((file, dir));
    }
    let flat = module_dir.join(format!("{name}.rs"));
    let nested = module_dir.join(name).join("mod.rs");
    match (flat.is_file(), nested.is_file()) {
        (true, false) => Ok((flat, module_dir.join(name))),
        (false, true) => Ok((nested, module_dir.join(name))),
        (true, true) => Err(format!(
            "mod {name}: both {} and {}",
            flat.display(),
            nested.display()
        )),
        (false, false) => Err(format!(
            "mod {name}: no {} or {}",
            flat.display(),
            nested.display()
        )),
    }
}

/// The components of `sources`, in file order.
pub fn components(sources: &[Source]) -> Result<Vec<Component>, String> {
    let mut out = Vec::new();
    for (file, source) in sources.iter().enumerate() {
        collect(&source.file.items, file, &mut out)?;
    }
    Ok(out)
}

fn collect(items: &[Item], file: usize, out: &mut Vec<Component>) -> Result<(), String> {
    for item in items {
        match item {
            Item::Fn(f)
                if f.attrs.iter().any(|a| {
                    a.path()
                        .segments
                        .last()
                        .is_some_and(|s| s.ident == "component")
                }) =>
            {
                out.push(Component {
                    name: f.sig.ident.to_string(),
                    file,
                    alias_of: None,
                });
            }
            Item::Macro(m) if m.mac.path.is_ident("alias") => {
                let idents: Vec<String> = m
                    .mac
                    .tokens
                    .clone()
                    .into_iter()
                    .filter_map(|t| match t {
                        TokenTree::Ident(i) => Some(i.to_string()),
                        _ => None,
                    })
                    .collect();
                let (Some(target), Some(name)) = (idents.first(), idents.last()) else {
                    return Err("alias! without a target and a name".into());
                };
                out.push(Component {
                    name: name.clone(),
                    file,
                    alias_of: Some(target.clone()),
                });
            }
            Item::Mod(m) if !is_test_only(&m.attrs) => {
                if let Some((_, inner)) = &m.content {
                    collect(inner, file, out)?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(files: &[(&str, &str)]) -> (tempdir::Dir, PathBuf) {
        let dir = tempdir::Dir::new();
        for (name, text) in files {
            let path = dir.0.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        let lib = dir.0.join("lib.rs");
        (dir, lib)
    }

    mod tempdir {
        pub struct Dir(pub std::path::PathBuf);
        impl Dir {
            pub fn new() -> Self {
                static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
                let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.tmp");
                let path = root.join(format!("checks-{}-{n}", std::process::id()));
                std::fs::create_dir_all(&path).unwrap();
                Self(path)
            }
        }
        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    fn names(files: &[(&str, &str)]) -> Vec<String> {
        let (_dir, lib) = tree(files);
        let sources = sources(&lib).unwrap();
        components(&sources)
            .unwrap()
            .into_iter()
            .map(|c| c.name)
            .collect()
    }

    #[test]
    fn test_only_modules_are_not_scanned_at_any_depth() {
        let found = names(&[
            (
                "lib.rs",
                "mod controls { #[cfg(test)] mod tests; } #[cfg(test)] #[path = \"isolated.rs\"] mod tests;",
            ),
            ("controls/tests.rs", "#[component] pub fn Hidden() {}"),
            ("isolated.rs", "#[component] pub fn Isolated() {}"),
        ]);
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn components_follow_mod_items_and_path_attributes() {
        let found = names(&[
            (
                "lib.rs",
                "mod style; #[cfg(test)] mod tests; #[component] pub fn Root() {}",
            ),
            (
                "style.rs",
                "mod knob; #[path = \"far/fader.rs\"] mod fader;",
            ),
            (
                "style/knob.rs",
                "#[component] #[doc = \"k\"] pub fn Knob() {} alias!(Knob, KnobVariant::Small, Dial);",
            ),
            ("far/fader.rs", "#[component] pub fn Fader() {}"),
            ("tests.rs", "#[component] pub fn NotCompiled() {}"),
        ]);
        assert_eq!(found, ["Root", "Knob", "Dial", "Fader"]);
    }

    #[test]
    fn a_missing_module_file_is_an_error() {
        let (_dir, lib) = tree(&[("lib.rs", "mod gone;")]);
        assert!(sources(&lib).is_err());
    }
}
