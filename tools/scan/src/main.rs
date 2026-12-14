//! Reads ELY components' render trees from their Rust sources (docs/similarity.md).
//! Stdin: a JSON list of `{path, crate, name, source}`. Stdout: per component its tree and what cannot be read.

use std::{
    collections::HashMap,
    io::{Read, Write},
};

use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use serde_json::{Value, json};
use syn::{Block, Expr, Item, Pat, Stmt, UseTree, spanned::Spanned, visit::Visit};

/// NSH's element constructors (`nsh_core::prelude`).
const PRIMITIVES: &[&str] = &[
    "canvas", "image", "input_accessory_view", "overlay", "scroll", "shader", "svg", "text", "video", "view",
    "list", "web_view", "web_view_html",
];
/// `nsh_base`'s element constructors: its components (`#[component]`), `input`, the resizable rows and the dialogs and
/// navigation `nsh-js` makes.
const NSH_BASE: &[&str] = &[
    "accordion", "accordion_header", "accordion_item", "accordion_panel", "accordion_trigger", "alert_dialog", "arc",
    "area", "avatar", "avatar_group", "bar", "button", "calendar", "carousel", "carousel_content", "carousel_item",
    "carousel_next", "carousel_pagination", "carousel_pagination_item", "carousel_previous", "cell", "checkbox",
    "collapsible", "color_area", "color_eye_dropper", "color_field", "color_picker", "color_slider", "color_swatch",
    "combobox", "command", "context_menu", "data_table", "date_picker", "dialog", "diff_view", "dock_area", "dot",
    "editor", "grid", "h_resizable", "hover_card", "input", "line", "link", "menu", "menu_item", "menu_separator",
    "nav_page", "nav_stack", "number_input", "otp_input", "pagination", "pie", "plot", "plot_appear_scope",
    "plot_axis", "plot_label", "popover", "progress", "radial_grid", "radial_line", "radio", "radio_group",
    "resizable_panel", "resizable_panel_group", "resize_handle", "rich_editor", "rule", "sankey", "scrollbar",
    "select", "sheet", "slider", "submenu", "switch", "tab", "table", "table_body", "table_caption", "table_cell",
    "table_footer", "table_head", "table_header", "table_row", "tabs", "text_view", "time_field", "toast",
    "toast_stack", "toggle", "toggle_group", "toolbar", "toolbar_group", "toolbar_separator", "tooltip", "tree",
    "treemap", "v_resizable",
];
/// `Painter`'s drawing calls: a canvas node's leaves, one per call site, so canvases compare by what they draw.
const PAINT: &[&str] = &[
    "arc", "arc_counterclockwise", "arc_to", "bezier_curve_to", "clear_rect", "clip", "clip_path", "clip_with",
    "close_path", "draw_image", "draw_image_part", "ellipse", "fill", "fill_path", "fill_rect", "fill_svg", "fill_text",
    "fill_text_max_width", "fill_with", "line_to", "move_to", "quadratic_curve_to", "rect", "round_rect",
    "round_rect_corners", "stroke", "stroke_path", "stroke_rect", "stroke_svg", "stroke_text", "stroke_text_max_width",
];
const BASE_CRATE: &str = "ely-base";
/// Path roots that name this crate or ely-nsh-base.
const LOCAL: &[&str] = &["crate", "self", "super", "ely_nsh_base"];
/// Token modules: `color::input()` is a theme color, not the `input` element.
const TOKENS: &[&str] = &["color"];

/// What a call makes.
enum Callee {
    Element(String),
    Helper,
    Unresolved,
    Other,
}

#[derive(Clone)]
struct Node {
    label: String,
    children: Vec<Node>,
}

impl Node {
    fn json(&self) -> Value {
        json!({ "label": self.label, "children": self.children.iter().map(Node::json).collect::<Vec<_>>() })
    }
}

struct Binding {
    nodes: Vec<Node>,
    used: bool,
    line: usize,
}

struct Reader<'a> {
    constructors: &'a HashMap<String, String>,
    helpers: Vec<String>,
    scopes: Vec<HashMap<String, Binding>>,
    returns: Vec<Vec<Node>>,
    errors: Vec<String>,
}

fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

fn line(node: &impl Spanned) -> usize {
    node.span().start().line
}

/// The member of `arg` when it is a literal `…Variant::Member`.
fn variant(arg: &Expr) -> Option<String> {
    let Expr::Path(p) = arg else { return None };
    let segments: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
    let [.., kind, member] = segments.as_slice() else { return None };
    kind.ends_with("Variant").then(|| member.to_lowercase())
}

impl Reader<'_> {
    fn error(&mut self, at: usize, message: &str) {
        self.errors.push(format!("line {at}: {message}"));
    }

    /// What a call to `path` makes.
    fn callee(&self, path: &syn::Path) -> Callee {
        let segments: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let Some((last, prefix)) = segments.split_last() else { return Callee::Other };
        if prefix.last().is_some_and(|module| TOKENS.contains(&module.as_str())) {
            return Callee::Other;
        }
        let constructor = self.constructors.get(last);
        match prefix.first().map(String::as_str) {
            Some("nsh_base") if NSH_BASE.contains(&last.as_str()) => Callee::Element(format!("nsh_base::{last}")),
            Some("nsh_base") => Callee::Other,
            Some("nsh_core") if PRIMITIVES.contains(&last.as_str()) => Callee::Element(last.clone()),
            Some("nsh_core") => Callee::Other,
            None => match constructor {
                Some(label) => Callee::Element(label.clone()),
                None if self.helpers.contains(last) => Callee::Helper,
                None => Callee::Other,
            },
            Some(root) if LOCAL.contains(&root) => match constructor {
                Some(label) => Callee::Element(label.clone()),
                None if self.helpers.contains(last) => Callee::Helper,
                None => Callee::Other,
            },
            Some(_) if constructor.is_some() || NSH_BASE.contains(&last.as_str()) => Callee::Unresolved,
            Some(_) => Callee::Other,
        }
    }

    fn calls_constructor(&self, tokens: TokenStream) -> bool {
        let tokens: Vec<TokenTree> = tokens.into_iter().collect();
        tokens.iter().enumerate().any(|(i, token)| match token {
            TokenTree::Ident(ident) => {
                self.constructors.contains_key(&ident.to_string())
                    && matches!(tokens.get(i + 1), Some(TokenTree::Group(g)) if g.delimiter() == proc_macro2::Delimiter::Parenthesis)
            }
            TokenTree::Group(group) => self.calls_constructor(group.stream()),
            _ => false,
        })
    }

    fn mac(&mut self, mac: &syn::Macro) {
        if self.calls_constructor(mac.tokens.clone()) {
            self.error(line(mac), "a constructor inside a macro: call it outside");
        }
    }

    fn all<'e>(&mut self, exprs: impl IntoIterator<Item = &'e Expr>) -> Vec<Node> {
        exprs.into_iter().flat_map(|e| self.expr(e)).collect()
    }

    fn expr(&mut self, e: &Expr) -> Vec<Node> {
        match e {
            Expr::Call(call) => {
                let mut args = self.all(&call.args);
                if let Expr::Path(p) = &*call.func
                    && let Some(name) = p.path.get_ident().map(|i| i.to_string())
                    && self.scopes.iter().any(|s| s.get(&name).is_some_and(|b| !b.nodes.is_empty()))
                {
                    let mut nodes = self.take(&name);
                    nodes.append(&mut args);
                    return nodes;
                }
                if let Expr::Path(p) = &*call.func {
                    match self.callee(&p.path) {
                        Callee::Element(label) => {
                            let mut children = args;
                            if label == "canvas" {
                                let mut paint = Paint(Vec::new());
                                call.args.iter().for_each(|a| paint.visit_expr(a));
                                children.extend(paint.0.into_iter().map(|op| Node { label: format!("paint.{op}"), children: Vec::new() }));
                            }
                            return vec![Node { label, children }];
                        }
                        Callee::Helper => {
                            self.error(line(call), "a helper fn returns an element: write the tree in the component")
                        }
                        Callee::Unresolved => self.error(line(call), "a constructor by a path the scanner cannot resolve"),
                        Callee::Other => {}
                    }
                }
                args
            }
            Expr::MethodCall(m) => {
                let mut base = self.expr(&m.receiver);
                let args = self.all(&m.args);
                if m.method == "variant"
                    && base.len() == 1
                    && let Some(member) = m.args.first().and_then(variant)
                {
                    base[0].label += &format!("[{member}]");
                }
                match base.len() {
                    0 => args,
                    1 => {
                        base[0].children.extend(args);
                        base
                    }
                    _ => {
                        if !args.is_empty() {
                            self.error(line(m), "a method takes elements for several elements");
                        }
                        base
                    }
                }
            }
            Expr::Closure(c) => {
                self.returns.push(Vec::new());
                let mut nodes = self.expr(&c.body);
                nodes.extend(self.returns.pop().unwrap());
                nodes
            }
            Expr::Block(b) => self.block(&b.block),
            Expr::Unsafe(b) => self.block(&b.block),
            Expr::Async(b) => self.block(&b.block),
            Expr::If(i) => {
                let mut nodes = self.expr(&i.cond);
                nodes.extend(self.block(&i.then_branch));
                if let Some((_, other)) = &i.else_branch {
                    nodes.extend(self.expr(other));
                }
                nodes
            }
            Expr::Match(m) => {
                let mut nodes = self.expr(&m.expr);
                for arm in &m.arms {
                    nodes.extend(self.expr(&arm.body));
                }
                nodes
            }
            Expr::Path(p) => match p.path.get_ident().map(|i| i.to_string()) {
                Some(name) => self.take(&name),
                None => Vec::new(),
            },
            Expr::Macro(m) => {
                self.mac(&m.mac);
                Vec::new()
            }
            Expr::Paren(p) => self.expr(&p.expr),
            Expr::Group(g) => self.expr(&g.expr),
            Expr::Reference(r) => self.expr(&r.expr),
            Expr::Try(t) => self.expr(&t.expr),
            Expr::Await(a) => self.expr(&a.base),
            Expr::Unary(u) => self.expr(&u.expr),
            Expr::Cast(c) => self.expr(&c.expr),
            Expr::Field(f) => self.expr(&f.base),
            Expr::Return(r) => {
                let nodes = r.expr.as_deref().map(|e| self.expr(e)).unwrap_or_default();
                self.returns.last_mut().unwrap().extend(nodes);
                Vec::new()
            }
            Expr::Let(l) => self.expr(&l.expr),
            Expr::Array(a) => self.all(&a.elems),
            Expr::Tuple(t) => self.all(&t.elems),
            Expr::Binary(b) => self.all([&*b.left, &*b.right]),
            Expr::Index(i) => self.all([&*i.expr, &*i.index]),
            Expr::Struct(s) => self.all(s.fields.iter().map(|f| &f.expr)),
            Expr::Lit(_) | Expr::Range(_) | Expr::Continue(_) | Expr::Break(_) | Expr::Infer(_) => Vec::new(),
            other => {
                let mut finder = Finder { reader: &*self, found: false };
                finder.visit_expr(other);
                if finder.found {
                    self.error(line(other), "an element inside an expression the scanner does not read");
                }
                Vec::new()
            }
        }
    }

    /// The nodes bound to `name`, at each use (a binding moves once; branches each use it).
    fn take(&mut self, name: &str) -> Vec<Node> {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(binding) = scope.get_mut(name) {
                binding.used = true;
                return binding.nodes.clone();
            }
        }
        Vec::new()
    }

    fn block(&mut self, block: &Block) -> Vec<Node> {
        self.scopes.push(HashMap::new());
        let mut tail = Vec::new();
        for stmt in &block.stmts {
            match stmt {
                Stmt::Local(local) => {
                    let nodes = local.init.as_ref().map(|init| self.expr(&init.expr)).unwrap_or_default();
                    match &local.pat {
                        Pat::Ident(p) => {
                            let name = p.ident.to_string();
                            let shadows = self.scopes.iter().filter_map(|s| s.get(&name)).any(|b| !b.nodes.is_empty());
                            if shadows || (!nodes.is_empty() && self.scopes.iter().any(|s| s.contains_key(&name))) {
                                self.error(line(local), &format!("`{name}` shadows a binding and an element is involved"));
                            }
                            let binding = Binding { nodes, used: false, line: line(local) };
                            self.scopes.last_mut().unwrap().insert(name, binding);
                        }
                        _ if !nodes.is_empty() => self.error(line(local), "an element bound by a pattern"),
                        _ => {}
                    }
                }
                Stmt::Expr(e, semi) => {
                    let nodes = self.expr(e);
                    if semi.is_some() && !nodes.is_empty() {
                        self.error(line(e), "an element built and dropped");
                    } else if semi.is_none() {
                        tail = nodes;
                    }
                }
                Stmt::Macro(m) => self.mac(&m.mac),
                Stmt::Item(item) => {
                    if self.calls_constructor(item.to_token_stream()) {
                        self.error(line(item), "a nested item builds elements");
                    }
                }
            }
        }
        let scope = self.scopes.pop().unwrap();
        let mut unused: Vec<_> = scope.into_iter().filter(|(_, b)| !b.used && !b.nodes.is_empty()).collect();
        unused.sort_by_key(|(_, b)| b.line);
        for (name, binding) in unused {
            self.error(binding.line, &format!("`{name}` holds an element that is never used"));
        }
        tail
    }
}

/// Whether an expression calls a constructor anywhere.
struct Finder<'r, 'a> {
    reader: &'r Reader<'a>,
    found: bool,
}

impl<'ast> Visit<'ast> for Finder<'_, '_> {
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let Expr::Path(p) = &*call.func {
            self.found |= !matches!(self.reader.callee(&p.path), Callee::Other);
        }
        syn::visit::visit_expr_call(self, call);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        self.found |= self.reader.calls_constructor(mac.tokens.clone());
    }
}

/// The drawing calls in a canvas's paint closure.
struct Paint(Vec<String>);

impl<'ast> Visit<'ast> for Paint {
    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        syn::visit::visit_expr_method_call(self, m);
        if PAINT.contains(&m.method.to_string().as_str()) {
            self.0.push(m.method.to_string());
        }
    }
}

/// Names `use` renames that are constructors.
fn renamed(tree: &UseTree, constructors: &HashMap<String, String>, out: &mut Vec<String>) {
    match tree {
        UseTree::Path(p) => renamed(&p.tree, constructors, out),
        UseTree::Group(g) => g.items.iter().for_each(|t| renamed(t, constructors, out)),
        UseTree::Rename(r) if constructors.contains_key(&r.ident.to_string()) => out.push(r.ident.to_string()),
        _ => {}
    }
}

fn read(component: &Value, constructors: &HashMap<String, String>) -> Value {
    let (name, source) = (component["name"].as_str().unwrap_or(""), component["source"].as_str().unwrap_or(""));
    let file = match syn::parse_file(source) {
        Ok(file) => file,
        Err(error) => return json!({ "tree": [], "errors": [format!("line {}: {error}", error.span().start().line)] }),
    };
    let mut reader = Reader { constructors, helpers: Vec::new(), scopes: Vec::new(), returns: vec![Vec::new()], errors: Vec::new() };
    let mut function = None;
    for item in &file.items {
        match item {
            Item::Fn(f) if f.sig.ident == name && f.attrs.iter().any(|a| a.path().is_ident("component")) => function = Some(f),
            Item::Fn(f) => {
                if f.sig.output.to_token_stream().to_string().contains("Element") {
                    reader.helpers.push(f.sig.ident.to_string());
                }
            }
            Item::Use(u) => {
                let mut names = Vec::new();
                renamed(&u.tree, constructors, &mut names);
                for n in names {
                    reader.error(line(u), &format!("`{n}` renamed by `use`: call it by its name"));
                }
            }
            _ => {}
        }
    }
    let Some(function) = function else {
        return json!({ "tree": [], "errors": [format!("no #[component] fn {name}")] });
    };
    let mut tree = reader.block(&function.block);
    tree.extend(reader.returns.pop().unwrap());
    json!({ "tree": tree.iter().map(Node::json).collect::<Vec<_>>(), "errors": reader.errors })
}

fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).expect("stdin");
    let components: Vec<Value> = serde_json::from_str(&input).expect("a JSON list of components");
    let mut constructors: HashMap<String, String> = PRIMITIVES.iter().map(|p| (p.to_string(), p.to_string())).collect();
    for c in components.iter().filter(|c| c["crate"] == BASE_CRATE) {
        let name = c["name"].as_str().unwrap_or("");
        constructors.insert(snake(name), name.to_string());
    }
    let out: Vec<Value> = components.iter().map(|c| read(c, &constructors)).collect();
    std::io::stdout().write_all(serde_json::to_string(&out).expect("JSON").as_bytes()).expect("stdout");
}
