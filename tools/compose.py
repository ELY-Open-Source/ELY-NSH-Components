"""Composite components 0361–2640 from declarative descriptions (A16, A19).
usage: python tools/compose.py [--check]   write every generated file, or fail when one is stale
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
    """What `ely_base` exports by name: styled items, Size and the nsh_base items it re-exports."""
    styled = (CRATES / "ely-base" / "src" / "styled" / "mod.rs").read_text(encoding="utf-8")
    names = {"Size", "SelectItem", "TreeItem"}
    for block in re.findall(r"pub use \w+::\{?([^;}]*)\}?;", styled):
        names |= {n.strip() for n in block.split(",") if n.strip()}
    return names


def open_brackets(lines):
    text = re.sub(r'"(?:\\.|[^"\\])*"', "", "\n".join(lines))
    return sum(text.count(c) for c in "([{") - sum(text.count(c) for c in ")]}")


def tree(source, name):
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

    return emit(nodes[0], "    ")


def props_struct(c):
    lines = [f"/// The props of [`{c['name']}`].", "#[derive(Debug, Clone, PartialEq, Props)]", f"pub struct {c['name']}Props {{"]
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


def component(c, aliases, names, digest):
    """The component's Rust source."""
    name = c["name"]
    body = [l.rstrip() for l in c.get("body", "").strip("\n").split("\n") if l.strip()]
    rendered = tree(c["tree"], name)
    code = "\n".join(body + rendered + [c.get("items", "")])
    typed = re.sub(r'"(?:\\.|[^"\\])*"', "", code + "\n" + "\n".join(p.partition("#")[0] for p in c.get("props", [])))
    used = sorted({n for n in names if re.search(rf"(?<![\w:.]){re.escape(n)}" + (r"\(" if n[0].islower() else r"\b"), typed)}, key=lambda n: (n[0].islower(), n))
    scope = f"Scope<{name}Event>" if c.get("events") else "Scope<NoEvent>"
    cx = "cx" if re.search(r"\bcx\b", code) else "_cx"
    lines = [f"//! {c['number']} {name}: {c['doc']} (compose {digest})", ""]
    lines += [f"use ely_base::{{{', '.join(used)}}};"] if used else []
    lines += ["use nsh_core::prelude::*;", ""]
    lines += ["use crate::copy;", ""] if "copy::" in code else []
    lines += [c["items"].strip("\n"), ""] if c.get("items") else []
    lines += props_struct(c) + [""]
    lines += variant_enum(c, aliases) + [""] if c.get("variants") else []
    lines += event_enum(c) + [""] if c.get("events") else []
    params = f"props: {name}Props" if cx == "_cx" and not c.get("events") else f"props: {name}Props, {cx}: {scope}"
    lines += [f"/// {c['doc']}", "#[component]", f"pub fn {name}({params}) -> impl IntoElement {{"]
    lines += ["    " + l if l else l for l in body]
    lines += rendered
    return "\n".join(lines + ["}", ""])


def library(domain, mains, hand, named, src):
    """The crate root: the copy module, hand-written modules (their `pub` items re-exported), then generated ones."""
    lines = [f"//! ELY {domain} components, generated by tools/compose.py from compose/{domain}/; composed of `ely-base` only.", ""]
    mods = sorted(hand + [snake(c["name"]) for c in mains])
    lines += ["mod copy;"] + [f"mod {m};" for m in mods] + [""]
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
              "    {", "        registry"]
    lines += [f"            .register::<{n}>()" for n in sorted([c["name"] for c in mains] + named)]
    lines[-1] += ";"
    return "\n".join(lines + ["    }", "}", ""])


def copy_module(domain, table):
    """The writer's copy, verbatim; `{name}` placeholders are filled with `str::replace`."""
    lines = [f"//! The writer's copy for compose/{domain}/, verbatim.", ""]
    lines += [f"pub(crate) const {key}: &str = {json.dumps(value, ensure_ascii=False)};" for key, value in table.items()]
    return "\n".join(lines + [""])


def test(c, crate, copy):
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
    source = "\n".join(lines + ["}", ""])
    imports = sorted({m for m in re.findall(r"\b([a-z][a-z0-9_]*)\(\)", c["probe"]) if m == snake(name)}
                     | set(re.findall(rf"(?<!::)\b({name}\w+)\b", c["probe"])))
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


def outputs():
    """Every generated path and its text."""
    catalog = {c["number"]: c["name"] for c in json.loads(CATALOG.read_text(encoding="utf-8"))}
    names = exports()
    out = {}
    main_rs = (TESTS / "main.rs").read_text(encoding="utf-8")
    folders = sorted(p for p in COMPOSE.iterdir() if p.is_dir())
    described = {folder: describe(folder, catalog) for folder in folders}
    sets = {c["name"]: f"ely/{folder.name}" for folder, d in described.items() for c in d[3] if "alias_of" not in c}
    for folder in folders:
        domain, crate = folder.name, f"ely_{folder.name}"
        hand, copy, sample, found = described[folder]
        digest = fingerprint(folder)
        mains = [c for c in found if "alias_of" not in c]
        aliases = {}
        for a in (c for c in found if "alias_of" in c):
            aliases.setdefault(a["alias_of"], {}).setdefault(a["variant"], []).append(a)
        src = CRATES / f"ely-{domain}" / "src"
        for c in mains:
            out[src / f"{snake(c['name'])}.rs"] = component(c, aliases.get(c["name"], {}), names, digest)
            out[TESTS / f"{snake(c['name'])}.rs"] = test(c, crate, copy)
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
    check = "--check" in sys.argv[1:]
    stale = {p: text for p, text in outputs().items() if not p.exists() or p.read_text(encoding="utf-8") != text}
    for p, text in stale.items():
        if check:
            print(f"stale: {p.relative_to(ROOT).as_posix()}")
        else:
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(text, encoding="utf-8")
    if check and stale:
        print("python tools/compose.py")
        return 1
    print(f"{'stale' if check else 'wrote'}: {len(stale)} file(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
