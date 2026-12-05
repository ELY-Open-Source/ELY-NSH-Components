//! Acceptance #3 (A39): the render code of two components that are no aliases overlaps by at most 80%.

use std::collections::{HashMap, HashSet, VecDeque};

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use similar::{Algorithm, capture_diff_slices, get_diff_ratio};
use syn::{File, Item, ItemFn, visit::Visit};

pub const LIMIT: f32 = 0.8;

/// A component's render code: its function body, then the bodies of the file's helpers in first-use order, with
/// local bindings and literals normalized.
pub fn render_tokens(file: &File, component: &str) -> Option<Vec<String>> {
    let fns: HashMap<String, &ItemFn> = file
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Fn(f) if !crate::modules::is_test_only(&f.attrs) => {
                Some((f.sig.ident.to_string(), f))
            }
            _ => None,
        })
        .collect();
    let root = fns.get(component)?;
    let mut order = vec![component.to_owned()];
    let mut seen: HashSet<String> = order.iter().cloned().collect();
    let mut queue = VecDeque::from([*root]);
    let mut out = Vec::new();
    while let Some(f) = queue.pop_front() {
        let mut bound = Bindings::default();
        bound.visit_item_fn(f);
        let mut tokens = Vec::new();
        flatten(f.block.to_token_stream(), &bound.0, &mut tokens);
        for t in &tokens {
            if fns.contains_key(t) && !bound.0.contains(t) && seen.insert(t.clone()) {
                order.push(t.clone());
                queue.push_back(fns[t]);
            }
        }
        out.extend(tokens);
    }
    Some(out)
}

#[derive(Default)]
struct Bindings(HashSet<String>);

impl<'a> Visit<'a> for Bindings {
    fn visit_pat_ident(&mut self, p: &'a syn::PatIdent) {
        self.0.insert(p.ident.to_string());
        syn::visit::visit_pat_ident(self, p);
    }
}

fn flatten(stream: TokenStream, bound: &HashSet<String>, out: &mut Vec<String>) {
    for tree in stream {
        match tree {
            TokenTree::Group(g) => {
                let (open, close) = match g.delimiter() {
                    Delimiter::Brace => ("{", "}"),
                    Delimiter::Bracket => ("[", "]"),
                    Delimiter::Parenthesis => ("(", ")"),
                    Delimiter::None => ("", ""),
                };
                out.push(open.into());
                flatten(g.stream(), bound, out);
                out.push(close.into());
            }
            TokenTree::Ident(i) => {
                let name = i.to_string();
                out.push(if bound.contains(&name) {
                    "$".into()
                } else {
                    name
                });
            }
            TokenTree::Punct(p) => out.push(p.as_char().to_string()),
            TokenTree::Literal(l) => {
                let text = l.to_string();
                out.push(if text.starts_with(|c: char| c.is_ascii_digit()) {
                    "0".into()
                } else {
                    "\"\"".into()
                });
            }
        }
    }
}

/// A unit's tokens as interned ids, and their counts sorted by id for the multiset bound.
pub struct Unit {
    pub name: String,
    ids: Vec<u32>,
    counts: Vec<(u32, u32)>,
}

pub fn units(named: Vec<(String, Vec<String>)>) -> Vec<Unit> {
    let mut intern: HashMap<String, u32> = HashMap::new();
    named
        .into_iter()
        .map(|(name, tokens)| {
            let ids: Vec<u32> = tokens
                .into_iter()
                .map(|t| {
                    let next = intern.len() as u32;
                    *intern.entry(t).or_insert(next)
                })
                .collect();
            let mut counts: HashMap<u32, u32> = HashMap::new();
            ids.iter().for_each(|i| *counts.entry(*i).or_default() += 1);
            let mut counts: Vec<(u32, u32)> = counts.into_iter().collect();
            counts.sort_unstable();
            Unit { name, ids, counts }
        })
        .collect()
}

/// 2·LCS / (|a| + |b|), after two upper bounds that cannot exceed it fall under the limit.
pub fn ratio(a: &Unit, b: &Unit) -> Option<f32> {
    let total = (a.ids.len() + b.ids.len()) as f32;
    if total == 0.0 || 2.0 * a.ids.len().min(b.ids.len()) as f32 / total <= LIMIT {
        return None;
    }
    let (mut i, mut j, mut common) = (0, 0, 0u32);
    while i < a.counts.len() && j < b.counts.len() {
        match a.counts[i].0.cmp(&b.counts[j].0) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                common += a.counts[i].1.min(b.counts[j].1);
                i += 1;
                j += 1;
            }
        }
    }
    if 2.0 * common as f32 / total <= LIMIT {
        return None;
    }
    let ops = capture_diff_slices(Algorithm::Myers, &a.ids, &b.ids);
    Some(get_diff_ratio(&ops, a.ids.len(), b.ids.len()))
}

/// Every pair over the limit, on all cores.
pub fn similar_pairs(units: &[Unit]) -> Vec<(String, String, f32)> {
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut found: Vec<(String, String, f32)> = std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..workers)
            .map(|w| {
                scope.spawn(move || {
                    let mut out = Vec::new();
                    for i in (w..units.len()).step_by(workers) {
                        for j in i + 1..units.len() {
                            if let Some(r) = ratio(&units[i], &units[j]).filter(|r| *r > LIMIT) {
                                out.push((units[i].name.clone(), units[j].name.clone(), r));
                            }
                        }
                    }
                    out
                })
            })
            .collect();
        jobs.into_iter()
            .flat_map(|j| j.join().expect("a similarity worker panicked"))
            .collect()
    });
    found.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(source: &str, name: &str) -> Vec<String> {
        render_tokens(&syn::parse_file(source).unwrap(), name).unwrap()
    }

    fn pair(a: &str, b: &str) -> Vec<(String, String, f32)> {
        similar_pairs(&units(vec![
            ("A".into(), tokens(a, "A")),
            ("B".into(), tokens(b, "B")),
        ]))
    }

    #[test]
    fn declarations_do_not_count_and_identical_bodies_pair() {
        let a = "pub struct AProps { a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8 }
                 fn A(props: AProps) { view().child(text(\"\")).child(view()) }";
        let b = "fn B() { view().child(text(\"x\")).child(view()) }";
        assert_eq!(pair(a, b).len(), 1);
    }

    #[test]
    fn renamed_locals_and_reordered_helpers_score_the_same() {
        let a =
            "fn A() { let w = 4; one(w); two(); } fn two() { b::y() } fn one(v: u8) { b::x(v) }";
        let b = "fn B() { let size = 9; one(size); two(); } fn one(n: u8) { b::x(n) } fn two() { b::y() }";
        assert_eq!(tokens(a, "A"), tokens(b, "B"));
    }

    #[test]
    fn a_shared_wrapper_does_not_hide_different_painters() {
        let a = "fn A() { paint([0; 4]) } fn paint(colors: [u32; 4]) { b::arc(colors).stroke().fill().close() }";
        let b = "fn B() { paint([0; 4]) } fn paint(colors: [u32; 4]) { b::grid(8, 8).cells(colors).label(\"\") }";
        assert!(pair(a, b).is_empty());
        assert!(tokens(a, "A").contains(&"arc".to_owned()));
    }

    #[test]
    fn external_names_stay_so_thin_composites_differ() {
        let a = "fn A() { base::knob().size(1) }";
        let b = "fn B() { base::fader().size(1) }";
        assert_ne!(tokens(a, "A"), tokens(b, "B"));
    }
}
