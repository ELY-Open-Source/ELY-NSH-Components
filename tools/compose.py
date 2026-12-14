"""Composite components 0361–2640 from declarative descriptions (A16, A19, A88).
usage: python tools/compose.py [--check] [--domain NAME]   write generated files, or fail when stale / non-overridable
A domain is `compose/<domain>/*.toml`; its crate is `crates/ely-<domain>`. See docs/compose.md.
"""
import hashlib
import json
import re
import sys
import tomllib
from pathlib import Path

from source import snake

ROOT = Path(__file__).resolve().parent.parent
COMPOSE = ROOT / "compose"
CRATES = ROOT / "crates"
TESTS = CRATES / "ely-ui" / "tests" / "ui"
DEMOS = ROOT / "gallery" / "demos"
PERF = ROOT / "perf"
CATALOG = ROOT / "catalog" / "catalog.json"
FIELDS = {"number", "name", "doc", "alias_of", "variant", "items", "props", "variants", "events", "body", "tree", "probe", "checks", "demo"}
STEP = re.compile(r"^(press|key|shows|hides|wait) (.+)$")


def exports():
    """What `ely_nsh_base` exports by name: styled items, Size and the nsh_base items it re-exports."""
    styled = (CRATES / "ely-base" / "src" / "styled" / "mod.rs").read_text(encoding="utf-8")
    names = {"Size", "SelectItem", "TreeItem"}
    for block in re.findall(r"pub use \w+::\{?([^;}]*)\}?;", styled):
        names |= {n.strip() for n in block.split(",") if n.strip()}
    return names


def open_brackets(lines):
    text = re.sub(r'"(?:\\.|[^"\\])*"', "", "\n".join(lines))
    return sum(text.count(c) for c in "([{") - sum(text.count(c) for c in ")]}")


def tree(source, name, indent="    "):
    """The indented tree as nested builder calls: deeper lines are `.child(…)` of the line above; `.` lines and lines inside open brackets continue it."""
    nodes = []
    for raw in source.strip("\n").split("\n"):
        if not raw.strip():
            continue
        depth = len(raw) - len(raw.lstrip(" "))
        line = raw.strip()
        if nodes and (line.startswith(".") or open_brackets(nodes[-1][1]) > 0):
            nodes[-1][1].append(line)
            continue
        if depth % 2:
            raise ValueError(f"{name}: tree indent is not a multiple of 2: {raw!r}")
        nodes.append([depth // 2, [line], []])
    if not nodes or nodes[0][0] != 0 or any(n[0] == 0 for n in nodes[1:]):
        raise ValueError(f"{name}: the tree needs exactly one root at indent 0")
    stack = []
    for node in nodes:
        while stack and stack[-1][0] >= node[0]:
            stack.pop()
        if stack:
            if node[0] != stack[-1][0] + 1:
                raise ValueError(f"{name}: tree skips a level at {node[1][0]!r}")
            stack[-1][2].append(node)
        stack.append(node)

    def emit(node, pad):
        head, *chain = node[1]
        lines = [pad + head] + [pad + "    " + c for c in chain]
        for child in node[2]:
            inner = emit(child, pad + "        ")
            lines.append(pad + "    .child(")
            lines += inner
            lines.append(pad + "    )")
        return lines

    return emit(nodes[0], indent)


def props_struct(c):
    lines = [f"/// The props of [`{c['name']}`].", "#[derive(Debug, Clone, Copy, PartialEq, Props)]", f"pub struct {c['name']}Props {{"]
    for spec in c.get("props", []):
        field, _, doc = spec.partition("#")
        key, _, kind = field.partition(":")
        lines += [f"    /// {doc.strip()}", "    #[prop(default)]", f"    pub {key.strip()}: Prop<{kind.strip()}>,"]
    return lines + ["}"]


def variant_enum(c, aliases):
    name = c["name"]
    lines = [f"/// The looks of [`{name}`].", "#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]", f"pub enum {name}Variant {{"]
    for i, spec in enumerate(c["variants"]):
        member, _, doc = spec.partition("#")
        lines.append(f"    /// {doc.strip()}")
        lines += [f"    /// Alias {a['number']} {a['name']}: {a['doc']}" for a in aliases.get(member.strip(), [])]
        lines += ["    #[default]"] if i == 0 else []
        lines.append(f"    {member.strip()},")
    return lines + ["}"]


def event_enum(c):
    lines = [f"/// What a [`{c['name']}`] reports.", "#[derive(Debug, Clone, PartialEq, Event)]", f"pub enum {c['name']}Event {{"]
    for spec in c["events"]:
        sig, _, doc = spec.partition("#")
        variant, args = re.match(r"(\w+(?:\([^)]*\))?)\s*(.*)", sig.strip()).groups()
        lines.append(f"    /// {doc.strip()}")
        lines += [f"    #[args({args.strip()})]"] if args.strip() else []
        lines.append(f"    {variant},")
    return lines + ["}"]


def transform_copy(text, known_keys, where):
    """Rewrite copy::KEY constants into runtime copy::KEY() calls and owned split helpers.
    Raises ValueError on any unclassified copy:: usage or &'static str helper."""
    # 1. Helper closure signatures taking &'static str for copy:: values (keep `press` taking literal "<").
    text = re.sub(
        r'let (split|words) = \|s: &\'static str\| s\.split\(" \| "\)\.map\(SharedString::from\)\.collect::<Vec<_>>\(\);',
        r'let \1 = |s: SharedString| ely_nsh_base::copy::parts(s);',
        text,
    )
    text = re.sub(
        r'let (nth|pick|word) = \|s: &\'static str, (\w+: (?:u32|bool))\| SharedString::from\(s\.split\(" \| "\)\.nth\(([^)]+)\)\.unwrap_or_default\(\)\);',
        r'let \1 = |s: SharedString, \2| ely_nsh_base::copy::part(s, \3);',
        text,
    )
    text = text.replace(
        "let pick = move |s: &'static str| split(s).get(props.priority.get() as usize).cloned().unwrap_or_default();",
        "let pick = move |s: SharedString| split(s).get(props.priority.get() as usize).cloned().unwrap_or_default();",
    )
    text = text.replace(
        "let field = move |i: usize, label: &'static str, unit: &'static str, top: f64, step: f64|",
        "let field = move |i: usize, label: SharedString, unit: SharedString, top: f64, step: f64|",
    )
    text = text.replace(
        "let lamp = move |label: &'static str, bit: u32|",
        "let lamp = move |label: SharedString, bit: u32|",
    )
    text = text.replace(
        'let pick = move |list: &str, i: u32| list.split(" | ").nth(i as usize).unwrap_or_default().to_owned();',
        'let pick = move |list: SharedString, i: u32| list.split(" | ").nth(i as usize).unwrap_or_default().to_owned();',
    )
    text = text.replace(
        "let spread = move |a: &str, b: &str| (today(b) - today(a)) * 100.0;",
        "let spread = move |a: SharedString, b: SharedString| (today(&b) - today(&a)) * 100.0;",
    )
    for line in text.splitlines():
        if "&'static str" in line and "let press = move |key: &'static str|" not in line:
            raise ValueError(f"{where}: unclassified &'static str helper: {line.strip()}")

    # 2. Tuple destructure from split_once (captured by multiple move closures -> use a zero-arg closure for second item).
    m_pair = re.search(r'let \((\w+), (\w+)\) = copy::([A-Z][A-Z0-9_]*)\b\.split_once\(" \| "\)\.unwrap_or_default\(\);', text)
    if m_pair:
        first, second, key = m_pair.groups()
        text = text.replace(
            m_pair.group(0),
            f"let {first} = ely_nsh_base::copy::part(copy::{key}(), 0);\nlet {second} = || ely_nsh_base::copy::part(copy::{key}(), 1);",
        )
        # Replace uses of `second` after its definition line with `second()`
        head, tail = text.split(f"let {second} = || ely_nsh_base::copy::part(copy::{key}(), 1);", 1)
        tail = re.sub(rf"\b{re.escape(second)}\b(?!\()", f"{second}()", tail)
        text = head + f"let {second} = || ely_nsh_base::copy::part(copy::{key}(), 1);" + tail

    # 3. Specific std::str calls expecting &str or owned String
    text = re.sub(r"\bString::from\(copy::([A-Z][A-Z0-9_]*)\b\)", r"copy::\1().to_string()", text)
    text = re.sub(r"copy::([A-Z][A-Z0-9_]*)\b\.to_owned\(\)", r"copy::\1().to_string()", text)
    text = re.sub(r"SelectItem::new\((\w+),\s*\1\)", r"SelectItem::new(\1.clone(), \1)", text)
    text = re.sub(r"SharedString::from\(\[([^\]]*copy::[^\]]*)\]\[", r"SharedString::from(&[\1][", text)
    text = text.replace(".hint(event)", ".hint(event.clone())")
    text = text.replace("let sides = [copy::PT_LONG, copy::PT_SHORT];", "let sides = || [copy::PT_LONG(), copy::PT_SHORT()];")
    text = text.replace("Some(sides[filter.get() as usize - 1])", "Some(sides()[filter.get() as usize - 1].as_str())")
    text = text.replace("f.iter().any(|x| x == a)", "f.iter().any(|x| x.as_str() == a.as_str())")
    text = text.replace('.replace("{wheel}", n)', '.replace("{wheel}", &n)')
    text = text.replace('.replace("{name}", n)', '.replace("{name}", &n)')
    if "map(move |(i, n)|" in text:
        text = text.replace("SharedString::from(n)", "n.clone()")
    text = text.replace(
        "if item.is_empty() { SharedString::from(s) } else { item }).duration(SharedString::from(s))",
        "if item.is_empty() { s.clone() } else { item }).duration(s)",
    )
    text = re.sub(r"(\.replace\([^,]+,\s*)copy::([A-Z][A-Z0-9_]*)\b(\))", r"\1&copy::\2()\3", text)
    text = re.sub(
        r'(\.replace\([^,]+,\s*)copy::([A-Z][A-Z0-9_]*)\b\.split\(" \| "\)\.nth\(((?:\([^()]*\)|[^()])+)\)\.unwrap_or_default\(\)(\))',
        r"\1&ely_nsh_base::copy::part(copy::\2(), \3)\4",
        text,
    )
    text = re.sub(
        r'row\.get\((\d+)\)\.map\(\|s\| s\.as_str\(\)\) == copy::([A-Z][A-Z0-9_]*)\b\.split\(" \| "\)\.nth\(([^)]+)\)',
        r"row.get(\1).cloned() == ely_nsh_base::copy::parts(copy::\2()).into_iter().nth(\3)",
        text,
    )
    text = re.sub(
        r'copy::([A-Z][A-Z0-9_]*)\b\.splitn\((\d+),\s*" \| "\)',
        r"ely_nsh_base::copy::parts_n(copy::\1(), \2).into_iter()",
        text,
    )
    text = re.sub(
        r'copy::([A-Z][A-Z0-9_]*)\b\.split\(" \| "\)((?:\.take\([^)]+\))?)\.map\(String::from\)',
        r"ely_nsh_base::copy::parts(copy::\1()).into_iter()\2.map(|p| p.to_string())",
        text,
    )
    text = re.sub(
        r'copy::([A-Z][A-Z0-9_]*)\b\.split\(" \| "\)',
        r"ely_nsh_base::copy::parts(copy::\1()).into_iter()",
        text,
    )

    # 4. Vec<SharedString> bindings that previously held Vec<&'static str>
    vec_vars = re.findall(r"let (\w+) = ely_nsh_base::copy::parts\(copy::[A-Z0-9_]+\(\)\)\.into_iter\(\)\.collect::<Vec<_>>\(\);", text)
    for var in vec_vars:
        text = re.sub(rf"\b{var}\.get\(([^)]+)\)\.copied\(\)", rf"{var}.get(\1).cloned()", text)
        text = re.sub(rf"\b{var}\[([^\]]+)\](?!\.)", rf"{var}[\1].clone()", text)
        text = re.sub(rf"(\.replace\([^,]+,\s*){var}\[([^\]]+)\]\.clone\(\)(\))", rf"\1&{var}[\2]\3", text)

    # 5. Remaining copy::KEY -> copy::KEY()
    def repl_key(match):
        k = match.group(1)
        if k not in known_keys:
            raise ValueError(f"{where}: unknown copy key {k}")
        return f"copy::{k}()"

    text = re.sub(r"copy::([A-Z][A-Z0-9_]*)\b(?!\()", repl_key, text)

    # 6. Branch expressions mixing copy::KEY() (SharedString) with ""
    out_lines = []
    for line in text.splitlines():
        if "copy::" in line and '""' in line:
            line = re.sub(r'else \{ "" \}', "else { SharedString::default() }", line)
            line = re.sub(r'\{ "" \} else\b', "{ SharedString::default() } else", line)
        out_lines.append(line)
    text = "\n".join(out_lines)

    # 7. Strict check: no bare copy::KEY or unhandled .split on copy::KEY()
    bare = re.findall(r"copy::([A-Z][A-Z0-9_]*)\b(?!\()", text)
    if bare:
        raise ValueError(f"{where}: unclassified bare copy keys: {bare}")
    if re.search(r"copy::[A-Z0-9_]+\(\)\.split", text):
        bad = [l.strip() for l in text.splitlines() if re.search(r"copy::[A-Z0-9_]+\(\)\.split", l)]
        raise ValueError(f"{where}: unhandled .split on copy: {bad}")
    return text


def component(c, aliases, names, digest, copy_keys):
    """The component's Rust source."""
    name = c["name"]
    raw_body = c.get("body", "")
    raw_tree = c["tree"]
    uses_copy = "copy::" in raw_body or "copy::" in raw_tree
    if uses_copy:
        # Transform body and tree together so cross-section bindings (e.g. split_once vars) rewrite consistently.
        sep = "\n__COMPOSE_SPLIT__\n"
        transformed = transform_copy(raw_body + sep + raw_tree, copy_keys, name)
        t_body, t_tree = transformed.split(sep, 1)
    else:
        t_body, t_tree = raw_body, raw_tree
    body = [l.rstrip() for l in t_body.strip("\n").split("\n") if l.strip()]
    indent = "            " if uses_copy else "    "
    rendered = tree(t_tree, name, indent=indent)
    code = "\n".join(body + rendered + [c.get("items", "")])
    typed = re.sub(r'"(?:\\.|[^"\\])*"', "", code + "\n" + "\n".join(p.partition("#")[0] for p in c.get("props", [])))
    calls = set(re.findall(r"(?<![\w:.])([a-z][A-Za-z0-9_]*)\(", typed))
    types = set(re.findall(r"(?<![\w:.])([A-Z][A-Za-z0-9_]*)\b", typed))
    used = sorted(names & (calls | types), key=lambda n: (n[0].islower(), n))
    scope = f"Scope<{name}Event>" if c.get("events") else "Scope<NoEvent>"
    cx = "cx" if re.search(r"\bcx\b", code) else "_cx"
    lines = [f"//! {c['number']} {name}: {c['doc']} (compose {digest})", ""]
    lines += [f"use ely_nsh_base::{{{', '.join(used)}}};"] if used else []
    lines += ["use nsh_core::prelude::*;", ""]
    lines += ["use crate::copy;", ""] if uses_copy else []
    lines += [c["items"].strip("\n"), ""] if c.get("items") else []
    lines += props_struct(c) + [""]
    lines += variant_enum(c, aliases) + [""] if c.get("variants") else []
    lines += event_enum(c) + [""] if c.get("events") else []
    params = f"props: {name}Props" if cx == "_cx" and not c.get("events") else f"props: {name}Props, {cx}: {scope}"
    lines += [f"/// {c['doc']}", "#[component]", f"pub fn {name}({params}) -> impl IntoElement {{"]
    if uses_copy:
        lines += ["    dynamic(move || {", "        copy::track();", "        untracked(|| {"]
        lines += ["            " + l if l else l for l in body]
        lines += rendered
        lines += ["        })", "    })"]
    else:
        lines += ["    " + l if l else l for l in body]
        lines += rendered
    return "\n".join(lines + ["}", ""])


def library(domain, mains, hand, named, src):
    """The crate root: the copy module, hand-written modules (their `pub` items re-exported), then generated ones."""
    lines = [f"//! ELY {domain} components, generated by tools/compose.py from compose/{domain}/; composed of `ely-nsh-base` only.", ""]
    mods = sorted(hand + [snake(c["name"]) for c in mains])
    lines += ["pub mod copy;"] + [f"mod {m};" for m in mods] + [""]
    generated = {snake(c["name"]): c for c in mains}
    for m in mods:
        if m in generated:
            c = generated[m]
            items = [c["name"], f"{c['name']}Element", f"{c['name']}Props", m]
            items += [f"{c['name']}Event"] if c.get("events") else []
            items += [f"{c['name']}Variant"] if c.get("variants") else []
            items += re.findall(r"^pub (?:struct|enum) (\w+)", c.get("items", ""), re.M)
        else:
            text = (src / f"{m}.rs").read_text(encoding="utf-8")
            items = re.findall(r"^pub (?:struct|enum|fn) (\w+)", text, re.M)
            items += [f"{n}Element" for n in re.findall(r"#\[component\]\s*pub fn (\w+)", text)]
            items += [snake(n) for n in re.findall(r"#\[component\]\s*pub fn (\w+)", text)]
        lines.append(f"pub use {m}::{{{', '.join(sorted(set(items)))}}};")
    lines += ["", "use nsh_core::prelude::{Registry, native_module};", "", f'#[native_module("ely/{domain}")]',
              "fn native(registry: &mut Registry) {",
              "    // One block keeps the set one gate: the web loads the domain as one side module (nsh MAX_LAZY = 127).",
              "    {", "        copy::register();", "        registry"]
    lines += [f"            .register::<{n}>()" for n in sorted([c["name"] for c in mains] + named)]
    lines[-1] += ";"
    return "\n".join(lines + ["    }", "}", ""])


def copy_module(domain, table):
    """The writer's copy, overridable at runtime via `ely_nsh_base::copy` / `DomainCopy`."""
    lines = [f"//! The writer's copy for compose/{domain}/, overridable at runtime via `ely_nsh_base::copy` / `DomainCopy`.", "",
             "ely_nsh_base::domain_copy!(", f"    {json.dumps(domain, ensure_ascii=False)},"]
    for key in sorted(table):
        lines.append(f"    {key} => {json.dumps(table[key], ensure_ascii=False)},")
    return "\n".join(lines + [");", ""])


def override_value(default_text, key_index):
    """Synthesize a short unique override value preserving `" | "` segment count and `{name}` placeholders."""
    segs = default_text.split(" | ")
    out = []
    for seg_index, seg in enumerate(segs):
        placeholders = re.findall(r"\{[a-z0-9_]+\}", seg)
        parts = [f"QV{key_index}S{seg_index}", *placeholders]
        out.append(" ".join(parts))
    return " | ".join(out)


def test(c, crate, domain, copy):
    name, fn = c["name"], snake(c["name"])
    manual = any(s.startswith("wait ") for s in c["checks"])
    lines = [f"//! {c['number']} {name}: generated from compose; renders and answers its checks.", "",
             "use nsh_core::prelude::*;", "", f"use crate::{'start_on' if manual else 'start'};", "", "#[component]", "fn Probe() -> impl IntoElement {",
             '    let said = signal(SharedString::from("-"));',
             f"    scroll().child(view().child(text(move || format!(\"said:{{}}\", said.get()))).child({c['probe'].strip()}))", "}", "",
             "#[test]", f"fn {fn}_answers_its_checks() {{"]
    acts = any(STEP.match(s).group(1) in ("press", "key", "wait") for s in c["checks"])
    start = "start_on::<Probe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH))" if manual else "start::<Probe>()"
    lines += [f"    let ({'mut ' if acts else ''}app, _) = {start};"]
    lines += ["    app.pause_clock().unwrap();"] if manual else []
    settle = [] if manual else ['    assert!(app.settle(), "the app never settled");']
    if any(s.startswith("key ") for s in c["checks"]):
        lines += ['    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();']
    for step in c["checks"]:
        verb, arg = STEP.match(step).groups()
        arg = re.sub(r"@(\^?)([A-Z][A-Z0-9_]*)(?:#(\d+))?", lambda m: (str.upper if m.group(1) else str)(copy[m.group(2)].split(" | ")[int(m.group(3) or 0)]), arg)
        quoted = json.dumps(arg, ensure_ascii=False)
        lines += {
            "press": [f"    app.press({quoted}).unwrap();"] + settle,
            "key": [f"    app.press_key({quoted}).unwrap();"] + settle,
            "wait": [f"    app.run_for(std::time::Duration::from_millis({arg})).unwrap();"],
            "shows": [f'    assert!(app.screen().matches({quoted}).unwrap(), "missing {{}}; on screen: {{:?}}", {quoted}, app.screen().texts());'],
            "hides": [f'    assert!(!app.screen().matches({quoted}).unwrap(), "still shows {{}}; on screen: {{:?}}", {quoted}, app.screen().texts());'],
        }[verb]
    lines += ["}"]

    # Differential copy-override test for every component referencing `copy::`
    used_keys = sorted(set(re.findall(r"copy::([A-Z][A-Z0-9_]*)\b", c.get("body", "") + "\n" + c.get("tree", ""))))
    if used_keys:
        clock = "nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH)"
        pairs = ", ".join(
            f"({json.dumps(k)}.into(), {json.dumps(override_value(copy[k], i), ensure_ascii=False)}.into())"
            for i, k in enumerate(used_keys)
        )
        probe_expr = c["probe"].strip()
        if "message_bubble(" in (c.get("body", "") + c.get("tree", "")) and any(p.startswith("status: u32") for p in c.get("props", [])) and f"{fn}()" in probe_expr and ".status(" not in probe_expr:
            extra = f".status(2u32).variant({name}Variant::Outgoing)" if any(v.startswith("Outgoing") for v in c.get("variants", [])) else ".status(2u32)"
            probe_expr = probe_expr.replace(f"{fn}()", f"{fn}(){extra}", 1)
        # Probes wrapping a closed overlay/toast (`let open = signal(false)`) or popover/dialog with a prop trigger open via their first literal press/wait.
        reveal = []
        if "signal(false)" in probe_expr:
            for step in c["checks"]:
                verb, arg = STEP.match(step).groups()
                if verb == "press" and "@" not in arg:
                    reveal.append((verb, arg))
                elif verb == "wait" and reveal:
                    reveal.append((verb, arg))
                else:
                    break
        elif "popover(" in c.get("tree", "") or ("dialog(" in c.get("tree", "") and "let open = signal(false)" in c.get("body", "")):
            for step in c["checks"]:
                verb, arg = STEP.match(step).groups()
                if verb == "press":
                    if "@" not in arg:
                        reveal.append((verb, arg))
                    break
        def emit_reveal(var):
            out = []
            for verb, arg in reveal:
                if verb == "press":
                    out.append(f"    {var}.press({json.dumps(arg, ensure_ascii=False)}).unwrap();")
                    if not manual:
                        out.append(f'    assert!({var}.settle(), "the app never settled");')
                elif verb == "wait":
                    out.append(f"    {var}.run_for(std::time::Duration::from_millis({arg})).unwrap();")
            return out
        lines += [
            "",
            "fn copy_overrides() -> std::collections::BTreeMap<String, String> {",
            f"    std::collections::BTreeMap::from([{pairs}])",
            "}",
            "",
            "#[component]",
            "fn PreCopyProbe() -> impl IntoElement {",
            f"    {crate}::copy::register();",
            f"    ely_nsh_base::copy::set({json.dumps(domain)}, copy_overrides()).unwrap();",
            '    let said = signal(SharedString::from("-"));',
            f"    scroll().child(view().child(text(move || format!(\"said:{{}}\", said.get()))).child({probe_expr}))",
            "}",
            "",
            "#[component]",
            "fn LiveCopyProbe() -> impl IntoElement {",
            f"    on_key(\"ctrl+shift+f12\", |_| {{ {crate}::copy::register(); ely_nsh_base::copy::set({json.dumps(domain)}, copy_overrides()).unwrap(); }});",
            '    let said = signal(SharedString::from("-"));',
            f"    scroll().child(view().child(text(move || format!(\"said:{{}}\", said.get()))).child({probe_expr}))",
            "}",
            "",
            "#[test]",
            f"fn {fn}_overrides_copy() {{",
            f"    let {'mut ' if reveal or manual else ''}pre_app = crate::start_bare::<PreCopyProbe>({clock});",
        ]
        if manual:
            lines.append("    pre_app.pause_clock().unwrap();")
        lines += emit_reveal("pre_app")
        lines += [
            "    let pre = crate::screen_texts(&pre_app);",
            f"    let mut live = crate::start_bare::<LiveCopyProbe>({clock});",
        ]
        if manual:
            lines.append("    live.pause_clock().unwrap();")
        lines += [
            "    let before = crate::screen_texts(&live);",
            '    live.press_key("ctrl+shift+f12").unwrap();',
            '    assert!(live.settle(), "the app never settled");',
        ]
        lines += emit_reveal("live")
        lines += [
            "    let after = crate::screen_texts(&live);",
            '    assert_eq!(after, pre, "live override diverged from pre-set mount");',
            '    assert_ne!(after, before, "overriding copy did not change visible text");',
            '    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");',
            "}",
        ]

    source = "\n".join(lines + [""])
    imports = sorted({m for m in re.findall(r"\b([a-z][a-z0-9_]*)\(\)", source) if m == snake(name)}
                     | set(re.findall(rf"(?<!::)\b({name}\w+)\b", source)))
    return source.replace("use nsh_core::prelude::*;", f"use {crate}::{{{', '.join(imports)}}};\nuse nsh_core::prelude::*;")


def demo(c, domain, sets):
    jsx = c["demo"].strip("\n")
    tags = set(re.findall(r"<([A-Z]\w*)", jsx))
    nsh = sorted({"View"} | ({"signal"} if "signal(" in jsx else set()) | (tags & {"Text"}), key=str.lower)
    by_set = {}
    for tag in tags - {"View", "Text"} | {c["name"]}:
        by_set.setdefault(sets.get(tag, "ely/ui"), []).append(tag)
    head = [f'import {{ {", ".join(nsh)} }} from "nsh";']
    head += [f'import {{ {", ".join(sorted(names))} }} from "{spec}";' for spec, names in sorted(by_set.items())]
    head += [f'import {{ sample }} from "../samples/{domain}";'] if "sample." in jsx else []
    body = ["", f"/** {c['number']} {c['name']}: {c['doc']} */", "export function Demo() {"]
    if jsx.lstrip().startswith("<"):
        body += ["  return (", '    <View class="gap-6">'] + ["      " + l for l in jsx.split("\n")] + ["    </View>", "  );"]
    else:
        body += ["  " + l if l else l for l in jsx.split("\n")]
    return "\n".join(head + body + ["}", ""])


def perf(c):
    title = f"{c['number']} {c['name']}"
    return "\n".join([
        'import { open, test } from "nsh/test";', 'import { measure } from "./measure";', "",
        f'test("{title}: switches themes", async () => {{', f'  const app = await open("../App.tsx", {{ storage: {{ page: "{c["number"]}" }} }});',
        f'  await measure(app, "{title} theme", async () => {{', '    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {',
        "      await app.press(theme);", "      await app.wait(200);",
        "    }", "  });", "}, 60_000);", ""])


def describe(folder, catalog):
    """One domain: its `*.toml` files merged; `hand`, `copy` and `sample` tables may sit in any of them."""
    hand, copy, sample, found = [], {}, {}, []
    for path in sorted(folder.glob("*.toml")):
        data = tomllib.loads(path.read_text(encoding="utf-8"))
        extra = set(data) - {"hand", "copy", "sample", "component"}
        if extra:
            raise ValueError(f"{path.name}: unknown tables {sorted(extra)}")
        hand += data.get("hand", [])
        for table, into in ((data.get("copy", {}), copy), (data.get("sample", {}), sample)):
            twice = set(table) & set(into)
            if twice:
                raise ValueError(f"{path.name}: keys defined twice {sorted(twice)}")
            into |= table
        found += data.get("component", [])
    for c in found:
        where = f"{folder.name}/{c.get('name')}"
        extra = set(c) - FIELDS
        if extra:
            raise ValueError(f"{where}: unknown fields {sorted(extra)}")
        if catalog.get(c["number"]) != c["name"]:
            raise ValueError(f"{where}: {c['number']} is {catalog.get(c['number'])} in the catalog")
        need = {"doc", "variant"} if "alias_of" in c else {"doc", "tree", "probe", "checks", "demo"}
        if need - set(c):
            raise ValueError(f"{where}: missing {sorted(need - set(c))}")
        for step in c.get("checks", []):
            if not STEP.match(step):
                raise ValueError(f"{where}: check {step!r} is not press/key/shows/hides")
        text = " ".join(str(c.get(k, "")) for k in ("body", "tree", "items")) + " ".join(c.get("checks", []))
        unknown = set(re.findall(r"copy::([A-Z][A-Z0-9_]*)", text)) | set(re.findall(r"@\^?([A-Z][A-Z0-9_]*)", text))
        if unknown - set(copy):
            raise ValueError(f"{where}: copy keys without text {sorted(unknown - set(copy))}")
        if set(re.findall(r"sample\.(\w+)", c.get("demo", ""))) - set(sample):
            raise ValueError(f"{where}: sample keys without text {sorted(set(re.findall(r'sample[.](\w+)', c['demo'])) - set(sample))}")
    return hand, copy, sample, found


def samples(domain, table):
    lines = [f"// The writer's sample data for compose/{domain}, verbatim; generated by tools/compose.py.", "",
             "/** Sample content the demos show. */", "export const sample = {"]
    lines += [f"  {key}: {json.dumps(value, ensure_ascii=False)}," for key, value in table.items()]
    return "\n".join(lines + ["};", ""])


def fingerprint(folder):
    """The first 8 hex digits of the SHA-256 of a domain's TOML text, the same under CRLF and LF checkouts."""
    text = "".join(p.read_text(encoding="utf-8") for p in sorted(folder.glob("*.toml")))
    return hashlib.sha256(text.encode("utf-8")).hexdigest()[:8]


def validate_copy(only_domains=None):
    """Verify every domain copy key across all crates is runtime-overridable (0 const &str, 0 bare copy::KEY)."""
    catalog = {c["number"]: c["name"] for c in json.loads(CATALOG.read_text(encoding="utf-8"))}
    folders = sorted(p for p in COMPOSE.iterdir() if p.is_dir() and (not only_domains or p.name in only_domains))
    failures = []
    total_keys = 0
    for folder in folders:
        domain = folder.name
        _, copy_table, _, _ = describe(folder, catalog)
        total_keys += len(copy_table)
        src = CRATES / f"ely-{domain}" / "src"
        copy_rs = src / "copy.rs"
        if not copy_rs.exists():
            failures.append(f"{domain}: missing copy.rs")
            continue
        text = copy_rs.read_text(encoding="utf-8")
        if re.search(r"\bconst\s+[A-Z][A-Z0-9_]*\s*:\s*&str\b", text):
            failures.append(f"{domain}: copy.rs still declares static `&str` constants")
        if f'ely_nsh_base::domain_copy!(\n    "{domain}",' not in text:
            failures.append(f"{domain}: copy.rs does not define keys via ely_nsh_base::domain_copy!")
        defined = set(re.findall(r"^\s+([A-Z][A-Z0-9_]*)\s*=>\s*\"", text, re.M))
        missing = sorted(set(copy_table) - defined)
        if missing:
            failures.append(f"{domain}: {len(missing)} non-overridable copy keys (first: {missing[0]})")
        for rs in sorted(src.glob("*.rs")):
            if rs.name in ("copy.rs", "lib.rs"):
                continue
            code = rs.read_text(encoding="utf-8")
            bare = sorted(set(re.findall(r"copy::([A-Z][A-Z0-9_]*)\b(?!\()", code)))
            if bare:
                failures.append(f"{domain}/{rs.name}: bare copy constant(s) {bare}")
    return total_keys, failures


def outputs(only_domains=None):
    """Every generated path and its text."""
    catalog = {c["number"]: c["name"] for c in json.loads(CATALOG.read_text(encoding="utf-8"))}
    names = exports()
    out = {}
    main_rs = (TESTS / "main.rs").read_text(encoding="utf-8")
    all_folders = sorted(p for p in COMPOSE.iterdir() if p.is_dir())
    described = {folder: describe(folder, catalog) for folder in all_folders}
    sets = {c["name"]: f"ely/{folder.name}" for folder, d in described.items() for c in d[3] if "alias_of" not in c}
    folders = [f for f in all_folders if not only_domains or f.name in only_domains]
    for folder in folders:
        domain, crate = folder.name, f"ely_nsh_{folder.name}"
        hand, copy, sample, found = described[folder]
        digest = fingerprint(folder)
        mains = [c for c in found if "alias_of" not in c]
        aliases = {}
        for a in (c for c in found if "alias_of" in c):
            aliases.setdefault(a["alias_of"], {}).setdefault(a["variant"], []).append(a)
        src = CRATES / f"ely-{domain}" / "src"
        copy_keys = set(copy)
        for c in mains:
            out[src / f"{snake(c['name'])}.rs"] = component(c, aliases.get(c["name"], {}), names, digest, copy_keys)
            out[TESTS / f"{snake(c['name'])}.rs"] = test(c, crate, domain, copy)
            out[DEMOS / f"{c['name']}.tsx"] = demo(c, domain, sets)
            out[PERF / f"{snake(c['name'])}.test.ts"] = perf(c)
            if f"mod {snake(c['name'])};" not in main_rs.split("\n"):
                main_rs = main_rs.rstrip("\n") + f"\nmod {snake(c['name'])};\n"
        named = [n for m in hand for n in re.findall(r"#\[component\]\s*pub fn (\w+)", (src / f"{m}.rs").read_text(encoding="utf-8"))]
        out[src / "lib.rs"] = library(domain, mains, hand, named, src)
        out[src / "copy.rs"] = copy_module(domain, copy)
        out[ROOT / "gallery" / "samples" / f"{domain}.ts"] = samples(domain, sample)
    out[TESTS / "main.rs"] = main_rs
    return out


def main():
    args = sys.argv[1:]
    check = "--check" in args
    only = None
    if "--domain" in args:
        i = args.index("--domain")
        only = set(args[i + 1].split(","))
    stale = {p: text for p, text in outputs(only).items() if not p.exists() or p.read_text(encoding="utf-8") != text}
    for p, text in stale.items():
        if check:
            print(f"stale: {p.relative_to(ROOT).as_posix()}")
        else:
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(text, encoding="utf-8", newline="\n")
    if check:
        total_keys, copy_failures = validate_copy(only)
        for f in copy_failures:
            print(f"copy: {f}")
        if stale or copy_failures:
            if stale:
                print("python tools/compose.py")
            return 1
        print(f"ok: 0 stale, {total_keys} copy keys verified (0 non-overridable)")
        return 0
    total_keys, copy_failures = validate_copy(only)
    if copy_failures:
        for f in copy_failures:
            print(f"copy: {f}")
        return 1
    print(f"wrote: {len(stale)} file(s); {total_keys} copy keys verified (0 non-overridable)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
