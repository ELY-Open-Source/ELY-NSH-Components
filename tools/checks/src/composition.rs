//! Acceptance #2 (A39): a composite's file names base components and a closed set of NSH and std names, nothing else.

use std::collections::HashSet;

use proc_macro2::TokenStream;
use syn::{
    Attribute, Expr, File, Item, Macro, Path, Token, UseTree,
    parse::Parser,
    punctuated::Punctuated,
    spanned::Spanned,
    visit::{self, Visit},
};

use crate::modules::is_test_only;

/// Imports a composite may name besides `crate::base`: NSH's reactive, prop and scope names, which draw nothing.
const IMPORTS: &[&str] = &[
    "nsh_core::prelude::component",
    "nsh_core::prelude::Props",
    "nsh_core::prelude::Event",
    "nsh_core::prelude::PropEnum",
    "nsh_core::prelude::Prop",
    "nsh_core::prelude::Scope",
    "nsh_core::prelude::IntoElement",
    "nsh_core::prelude::signal",
    "nsh_core::prelude::memo",
    "nsh_core::prelude::effect",
    "nsh_core::prelude::untracked",
    "nsh_core::prelude::batch",
    "nsh_core::prelude::Signal",
    "nsh_core::prelude::Memo",
    "nsh_core::prelude::px",
    "nsh_core::prelude::Points",
];
/// Roots of multi-segment paths that reach no element: the language and std.
const ROOTS: &[&str] = &[
    "Self", "std", "core", "Option", "Result", "Vec", "String", "Box", "Default",
];
const ATTRIBUTES: &[&str] = &[
    "component",
    "derive",
    "doc",
    "prop",
    "default",
    "args",
    "allow",
    "must_use",
    "inline",
];
const DERIVES: &[&str] = &[
    "Debug",
    "Clone",
    "Copy",
    "Default",
    "PartialEq",
    "Eq",
    "Hash",
    "PartialOrd",
    "Ord",
    "Props",
    "Event",
    "PropEnum",
];
/// Macros whose arguments are expressions, checked as the rest of the file is.
const EXPR_MACROS: &[&str] = &[
    "format",
    "vec",
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "panic",
    "unreachable",
    "log::debug",
    "log::info",
    "log::warn",
    "log::error",
];

/// Every name in `file` outside the allowed set, with its line.
pub fn violations(file: &File) -> Vec<(usize, String)> {
    let mut check = Check {
        local: HashSet::new(),
        imported: HashSet::new(),
        found: Vec::new(),
    };
    let items: Vec<&Item> = file.items.iter().filter(|i| !test_only(i)).collect();
    for item in &items {
        check.declare(item);
    }
    for item in items {
        check.item(item);
    }
    check.found.sort();
    check.found
}

fn test_only(item: &Item) -> bool {
    match item {
        Item::Mod(m) => is_test_only(&m.attrs),
        Item::Fn(f) => is_test_only(&f.attrs),
        Item::Impl(i) => is_test_only(&i.attrs),
        Item::Use(u) => is_test_only(&u.attrs),
        _ => false,
    }
}

struct Check {
    local: HashSet<String>,
    imported: HashSet<String>,
    found: Vec<(usize, String)>,
}

fn joined(path: &Path) -> String {
    let segments: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
    format!(
        "{}{}",
        if path.leading_colon.is_some() {
            "::"
        } else {
            ""
        },
        segments.join("::")
    )
}

impl Check {
    fn fail(&mut self, at: impl Spanned, what: String) {
        self.found.push((at.span().start().line, what));
    }

    fn declare(&mut self, item: &Item) {
        let name = match item {
            Item::Fn(f) => Some(&f.sig.ident),
            Item::Struct(s) => Some(&s.ident),
            Item::Enum(e) => Some(&e.ident),
            Item::Const(c) => Some(&c.ident),
            Item::Type(t) => Some(&t.ident),
            _ => None,
        };
        if let Some(name) = name {
            self.local.insert(name.to_string());
        }
        if let Item::Macro(m) = item
            && m.mac.path.is_ident("alias")
            && let Some(proc_macro2::TokenTree::Ident(name)) =
                m.mac.tokens.clone().into_iter().last()
        {
            self.local.insert(name.to_string());
        }
        if let Item::Use(u) = item {
            self.import(&u.tree, String::new());
        }
    }

    fn import(&mut self, tree: &UseTree, prefix: String) {
        match tree {
            UseTree::Path(p) => self.import(&p.tree, format!("{prefix}{}::", p.ident)),
            UseTree::Group(g) => g.items.iter().for_each(|t| self.import(t, prefix.clone())),
            UseTree::Name(n) => {
                let full = format!("{prefix}{}", n.ident);
                let base = full == "crate::base" || full.starts_with("crate::base::");
                if base || IMPORTS.contains(&full.as_str()) {
                    // `use a::b::{self}` brings `b`.
                    let name = if n.ident == "self" {
                        prefix.trim_end_matches("::").rsplit("::").next()
                    } else {
                        None
                    };
                    self.imported
                        .insert(name.map_or_else(|| n.ident.to_string(), str::to_owned));
                } else {
                    self.fail(n, format!("import {full}"));
                }
            }
            UseTree::Rename(r) => {
                self.fail(r, format!("import {prefix}{} as {}", r.ident, r.rename))
            }
            UseTree::Glob(g) => self.fail(g.star_token, format!("glob import {prefix}*")),
        }
    }

    fn item(&mut self, item: &Item) {
        match item {
            Item::Use(_) => {}
            Item::Macro(m) if m.mac.path.is_ident("alias") => self.alias(&m.mac),
            Item::Fn(_)
            | Item::Struct(_)
            | Item::Enum(_)
            | Item::Const(_)
            | Item::Type(_)
            | Item::Impl(_) => self.visit_item(item),
            other => self.fail(other, format!("item kind {}", item_kind(other))),
        }
    }

    /// `alias!(Target, TargetVariant::X, #[doc = ".."] Name)`: the target and the variant are checked as paths.
    fn alias(&mut self, mac: &Macro) {
        let parser = |input: syn::parse::ParseStream| {
            let target: syn::Type = input.parse()?;
            input.parse::<Token![,]>()?;
            let variant: Expr = input.parse()?;
            input.parse::<Token![,]>()?;
            input.call(Attribute::parse_outer)?;
            input.parse::<syn::Ident>()?;
            Ok((target, variant))
        };
        match parser.parse2(mac.tokens.clone()) {
            Ok((target, variant)) => {
                self.visit_type(&target);
                self.visit_expr(&variant);
            }
            Err(e) => self.fail(mac.path.span(), format!("alias! does not parse: {e}")),
        }
    }

    fn root_allowed(&self, path: &Path) -> bool {
        if path.leading_colon.is_some() {
            return false;
        }
        let mut segments = path.segments.iter().map(|s| s.ident.to_string());
        let first = segments.next().unwrap_or_default();
        if path.segments.len() == 1 {
            // A one-segment name resolves only to an import, an item or binding of this file, or the prelude.
            return true;
        }
        match first.as_str() {
            "crate" => segments.next().as_deref() == Some("base"),
            "self" => segments.next().is_some_and(|s| self.local.contains(&s)),
            _ => {
                ROOTS.contains(&first.as_str())
                    || self.local.contains(&first)
                    || self.imported.contains(&first)
            }
        }
    }
}

fn item_kind(item: &Item) -> &'static str {
    match item {
        Item::Mod(_) => "mod",
        Item::Macro(_) => "macro",
        Item::ExternCrate(_) => "extern crate",
        Item::Static(_) => "static",
        Item::Trait(_) | Item::TraitAlias(_) => "trait",
        Item::Union(_) => "union",
        Item::ForeignMod(_) => "extern block",
        _ => "unsupported",
    }
}

impl<'a> Visit<'a> for Check {
    fn visit_path(&mut self, path: &'a Path) {
        if !self.root_allowed(path) {
            self.fail(path, format!("path {}", joined(path)));
        }
        visit::visit_path(self, path);
    }

    fn visit_qself(&mut self, qself: &'a syn::QSelf) {
        self.visit_type(&qself.ty);
    }

    fn visit_attribute(&mut self, attr: &'a Attribute) {
        let name = joined(attr.path());
        if !ATTRIBUTES.contains(&name.as_str()) {
            return self.fail(attr, format!("attribute #[{name}]"));
        }
        if name == "derive" {
            let parsed = attr.parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated);
            match parsed {
                Ok(paths) => paths
                    .iter()
                    .filter(|p| !DERIVES.contains(&joined(p).as_str()))
                    .for_each(|p| self.fail(p, format!("derive {}", joined(p)))),
                Err(e) => self.fail(attr, format!("derive does not parse: {e}")),
            }
        }
    }

    fn visit_macro(&mut self, mac: &'a Macro) {
        let name = joined(&mac.path);
        if !EXPR_MACROS.contains(&name.as_str()) {
            return self.fail(mac, format!("macro {name}!"));
        }
        match expressions(mac.tokens.clone()) {
            Ok(exprs) => exprs.iter().for_each(|e| self.visit_expr(e)),
            Err(e) => self.fail(mac, format!("{name}! arguments do not parse: {e}")),
        }
    }

    fn visit_item(&mut self, item: &'a Item) {
        if test_only(item) {
            return;
        }
        match item {
            Item::Fn(_)
            | Item::Struct(_)
            | Item::Enum(_)
            | Item::Const(_)
            | Item::Type(_)
            | Item::Impl(_) => visit::visit_item(self, item),
            // Items inside functions follow the file's rules.
            Item::Use(u) => self.import(&u.tree, String::new()),
            other => self.fail(other, format!("item kind {}", item_kind(other))),
        }
    }
}

/// The comma-separated expressions of a macro call, or `value; count` as `vec!` takes them.
fn expressions(tokens: TokenStream) -> syn::Result<Vec<Expr>> {
    let list = Punctuated::<Expr, Token![,]>::parse_terminated.parse2(tokens.clone());
    list.map(|l| l.into_iter().collect()).or_else(|_| {
        let repeat = |input: syn::parse::ParseStream| {
            let value: Expr = input.parse()?;
            input.parse::<Token![;]>()?;
            Ok(vec![value, input.parse()?])
        };
        repeat.parse2(tokens)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(source: &str) -> Vec<String> {
        violations(&syn::parse_file(source).unwrap())
            .into_iter()
            .map(|(_, w)| w)
            .collect()
    }

    const OK: &str = r#"
        use crate::base::{self, Stack};
        use nsh_core::prelude::{component, Props, Scope, IntoElement, signal};
        #[derive(Debug, Clone, PartialEq, Props)]
        pub struct PanelProps { #[prop(default)] pub title: String }
        #[component]
        pub fn Panel(props: PanelProps, cx: Scope<()>) -> impl IntoElement {
            let open = signal(false);
            base::stack().child(helper(&props.title)).child(self::helper("x")).child(Stack::new())
        }
        fn helper(text: &str) -> impl IntoElement { crate::base::text(format!("{text}")) }
        #[cfg(test)]
        mod tests { use nsh_core::prelude::*; fn raw() { view(); } }
    "#;

    #[test]
    fn a_composite_of_base_components_passes() {
        assert_eq!(found(OK), Vec::<String>::new());
    }

    #[test]
    fn raw_controls_are_caught_in_every_form() {
        let cases = [
            (
                "fn f() { <nsh_base::Button as nsh_core::element::Component>::view(Default::default(), cx); }",
                "path nsh_base::Button",
            ),
            (
                "fn f() { ::nsh_core::prelude::view(); }",
                "path ::nsh_core::prelude::view",
            ),
            (
                "fn f() { base::stack().child(nsh_core::prelude::text(\"hi\")); }",
                "path nsh_core::prelude::text",
            ),
            (
                "use nsh_core::prelude::*;",
                "glob import nsh_core::prelude::*",
            ),
            (
                "use nsh_core::prelude::view as row;",
                "import nsh_core::prelude::view as row",
            ),
            (
                "use nsh_core::prelude::view;",
                "import nsh_core::prelude::view",
            ),
            (
                "fn f() { let v = nsh_core::prelude::view; v(); }",
                "path nsh_core::prelude::view",
            ),
            ("macro_rules! m { () => {} }", "item kind macro"),
            ("fn f() { include!(\"raw.rs\"); }", "macro include!"),
            ("mod inner {}", "item kind mod"),
            ("fn f() { super::raw(); }", "path super::raw"),
            (
                "fn f() { crate::style::knob::draw(); }",
                "path crate::style::knob::draw",
            ),
            (
                "fn f() { crate::headless::menu::item(); }",
                "path crate::headless::menu::item",
            ),
            (
                "fn f() { format!(\"{}\", nsh_core::canvas::paint()); }",
                "path nsh_core::canvas::paint",
            ),
            (
                "fn f() { fn g() { use nsh_core::prelude::canvas; } }",
                "import nsh_core::prelude::canvas",
            ),
            ("#[derive(Painter)] struct S;", "derive Painter"),
        ];
        for (source, expected) in cases {
            let found = found(source);
            assert!(found.iter().any(|f| f == expected), "{source}: {found:?}");
        }
    }

    #[test]
    fn self_paths_must_name_a_local_item() {
        assert_eq!(
            found("fn f() { self::helper(); } fn helper() {}"),
            Vec::<String>::new()
        );
        assert_eq!(found("fn f() { self::gone(); }"), ["path self::gone"]);
    }
}
