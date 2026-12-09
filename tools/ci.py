"""The ten acceptance checks of PRD §14 and the §9 lints, run on the sources.
usage: python tools/ci.py
"""
import json
import re
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path

import tokens

ROOT = Path(__file__).resolve().parent.parent
CATALOG = ROOT / "catalog" / "catalog.json"
MANIFEST = ROOT / "manifest.json"
CRATES = ROOT / "crates"
BASE_CRATE = "ely-base"
FACADE_CRATE = "ely-ui"
GENERATED = {"tokens.rs", "themes.rs"}
DOMAIN_DEPENDENCIES = {BASE_CRATE, "nsh-core", "log"}
LAST_BASE = 360
MAX_PROPS = 8
STATE_FLAGS = {"disabled", "checked", "selected", "open", "expanded", "pressed", "loading", "required", "read_only",
               "invalid", "indeterminate"}
PRIMITIVES = ("canvas", "image", "input_accessory_view", "overlay", "scroll", "shader", "svg", "text", "video",
              "view", "virtual_list", "web_view", "web_view_html")
NOT_YET = {
    3: "未实现：相似度工具在 T10",
    4: "未实现：demo/单测/六 target 快照门禁在 T10、T12",
    6: "未实现：全主题快照在 T12",
    8: "未实现：帧耗时采集在 T11",
    10: "未实现：Omarchy 主题跟随在 T13–T14",
}
TITLES = {
    1: "manifest 条目 2640，与清单差集为空",
    2: "0361–2640 不直接用非基础组件的底层控件",
    3: "结构相似度 > 80% 未合并的组件对为零",
    4: "每个组件有 demo、单测与六 target 快照",
    5: "token 有来源图片，组件代码无硬编码颜色、尺寸、时长",
    6: "全部主题快照，对比度失败为零",
    7: "交互组件有 role、label、键盘，移动端触控 ≥ 44pt",
    8: "测试设备上 60FPS，p95 ≤ 8.33ms，p99 ≤ 11ms",
    9: "props ≤ 8，无控制外观的布尔参数",
    10: "Omarchy 切换五套官方主题 ≤ 500ms",
}

HEADER = re.compile(r"^//! (\d{4}) ([A-Z][A-Za-z0-9]*):", re.M)
COMPONENT = re.compile(r"#\[component\]\s*pub fn (\w+)\(([^)]*)\)")
PROPS = re.compile(r"pub struct (\w+)Props \{(.*?)\n\}", re.S)
FIELD = re.compile(r"^\s*pub (\w+): ([^,]+),", re.M)
ENUM = re.compile(r"pub enum (\w+Variant) \{(.*?)\n\}", re.S)
IMPORT = re.compile(r"use ely_base::\{?([^;}]*)\}?;")
PRIMITIVE_CALL = re.compile(rf"(?<![\w.:])((?:\w+::)*)({'|'.join(PRIMITIVES)})\(")
PRIMITIVE_IMPORT = re.compile(rf"use nsh_core::[^;]*\b(?:{'|'.join(PRIMITIVES)})\b[^;]*;")
HANDLER = re.compile(r"\.on_(?:press|long_press|key\w*|pointer_\w+|mouse_\w+|drag\w*|change|scroll)\(|(?<![\w.:])on_key\(")

HARDCODED = [
    ("颜色", re.compile(r"(?<![\w.])(?:rgb|rgba|hsl|hsla|black|white|opaque_grey|transparent_black|transparent_white)\(")),
    ("颜色", re.compile(r"\b0x[0-9A-Fa-f]{6}(?:[0-9A-Fa-f]{2})?\b|\"#[0-9A-Fa-f]{3,8}\"|\b(?:Hsla|Rgba)\s*(?:\{|::\w+\()")),
    ("尺寸", re.compile(r"(?<![\w.])(?:px|Points)\(\s*-?(?:0*[1-9]\d*(?:\.\d+)?|0*\.\d*[1-9]\d*)\s*\)")),
    ("尺寸", re.compile(r"\.(?:w|h|size|min_w|min_h|max_w|max_h|p|px|py|pt|pr|pb|pl|m|mx|my|mt|mr|mb|ml|gap|gap_x|gap_y|"
                         r"rounded|border|text_size|line_height|top|left|right|bottom|inset)(?:_\d\w*\(|\(\s*-?\d)")),
    ("尺寸", re.compile(r"\.(?:rounded|text|shadow|border)_(?:xs|sm|md|lg|\d?xl)\(")),
    ("时长", re.compile(r"\.(?:duration|delay)\(\s*\d|Duration::from_\w+\(\s*\d|\.timing\([^,()]+,\s*\d")),
]
LINTS = [
    ("动画布局属性", re.compile(r"\banimate_layout\(|\bLayoutAnimation\b|\.transition_all\(|\btransition-all\b|"
                          r"transitionProperty:\s*\"all\"")),
    ("每帧写 signal", re.compile(r"\brequest_animation_frame\(|\brequestAnimationFrame\(")),
    ("写死帧率", re.compile(r"\b(?:60|120|144)\s*(?:\.0)?\s*(?:fps|hz)\b|1000(?:\.0)?\s*/\s*(?:60|120)\b|\b16\.6|\b8\.33|"
                        r"1(?:\.0)?\s*/\s*(?:60|120)(?:\.0)?\b", re.I)),
]


@dataclass
class Component:
    number: int
    name: str
    path: Path
    source: str
    interactive: bool
    props: list = field(default_factory=list)


@dataclass
class Result:
    number: int
    failures: list


def snake(name):
    return re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()


def code(source):
    """Lines of `source` without comments, numbered from 1."""
    return [(n, line.split("//", 1)[0]) for n, line in enumerate(source.splitlines(), 1)]


def parse(path, source):
    header, component = HEADER.search(source), COMPONENT.search(source)
    if not header and not component:
        return None
    if not header or not component:
        raise ValueError(f"{path}: a component file needs both `//! NNNN Name:` and `#[component] pub fn Name`")
    if header[2] != component[1]:
        raise ValueError(f"{path}: header names {header[2]}, the component is {component[1]}")
    props = PROPS.search(source)
    fields = FIELD.findall(props[2]) if props and props[1] == header[2] else []
    return Component(int(header[1]), header[2], path, source, "Scope<" in component[2] or bool(HANDLER.search(source)), fields)


def components(root=CRATES):
    found = []
    for path in sorted(root.glob("*/src/**/*.rs")):
        if path.name in GENERATED:
            continue
        if component := parse(path, path.read_text(encoding="utf-8")):
            found.append(component)
    return found


def crate_of(path):
    return path.relative_to(CRATES).parts[0]


def check_manifest(catalog, manifest):
    if manifest is None:
        return ["manifest.json 不存在"]
    expected = {(e["number"], e["name"]) for e in catalog}
    actual = {(e.get("number"), e.get("name")) for e in manifest}
    failures = [] if len(manifest) == len(catalog) else [f"条目数 {len(manifest)}，应为 {len(catalog)}"]
    failures += [f"缺 {n} {name}" for n, name in sorted(expected - actual)]
    failures += [f"多 {n} {name}" for n, name in sorted(actual - expected)]
    return failures


def metadata():
    out = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT, check=True,
                         capture_output=True, text=True).stdout
    return json.loads(out)["packages"]


def check_dependencies(packages):
    failures = []
    for package in packages:
        if package["name"] in (BASE_CRATE, FACADE_CRATE):
            continue
        for dep in package["dependencies"]:
            if dep["kind"] is None and dep["name"] not in DOMAIN_DEPENDENCIES:
                failures.append(f"{package['name']} 依赖 {dep['name']}")
    return failures


def check_composition(found):
    failures = []
    for c in found:
        base = crate_of(c.path) == BASE_CRATE
        if (c.number <= LAST_BASE) != base:
            failures.append(f"{c.path.name}: {c.number:04} 不应在 {crate_of(c.path)}")
        if base:
            continue
        imported = {name.strip() for group in IMPORT.findall(c.source) for name in group.split(",")}
        for n, line in code(c.source):
            if "nsh_base" in line:
                failures.append(f"{c.path.name}:{n}: 使用 nsh_base")
            if PRIMITIVE_IMPORT.search(line):
                failures.append(f"{c.path.name}:{n}: 导入底层控件")
            for path, name in PRIMITIVE_CALL.findall(line):
                if path.startswith("ely_base::") or (not path and name in imported):
                    continue
                failures.append(f"{c.path.name}:{n}: 底层控件 {path}{name}()")
    return failures


def check_hardcoded(paths):
    failures = []
    for path in paths:
        for n, line in code(path.read_text(encoding="utf-8")):
            for kind, pattern in HARDCODED:
                if pattern.search(line):
                    failures.append(f"{path.name}:{n}: 硬编码{kind}: {line.strip()}")
    return failures


def check_sources():
    try:
        tokens.validate(tokens.load())
    except ValueError as error:
        return [f"style/tokens.json: {error}"]
    return []


def check_access(found):
    base = {snake(c.name) for c in found if crate_of(c.path) == BASE_CRATE and c.interactive and access(c, set()) == []}
    failures = []
    for c in found:
        if c.interactive:
            failures += [f"{c.path.name}: {c.number:04} {c.name} 缺 {what}" for what in access(c, base)]
    return failures


def access(c, accessible_base):
    """What `c` lacks of role, label, keyboard and touch target; composing an accessible base control covers all."""
    if any(re.search(rf"(?<![\w.:]){name}\(", c.source) for name in accessible_base):
        return []
    native = "nsh_base::" in c.source
    names = {name for name, _ in c.props}
    lacks = []
    if not native and ".role(" not in c.source:
        lacks.append("role")
    if "label" not in names and ".accessibility_label(" not in c.source:
        lacks.append("label")
    if not native and "on_key" not in c.source:
        lacks.append("键盘")
    if "touch_slop(" not in c.source:
        lacks.append("44pt 触控目标")
    return lacks


def check_props(found):
    failures = []
    for c in found:
        if len(c.props) > MAX_PROPS:
            failures.append(f"{c.path.name}: {c.name} 有 {len(c.props)} 个 props")
        for name, kind in c.props:
            kind = kind.strip()
            if kind == "Prop<bool>" and name not in STATE_FLAGS:
                failures.append(f"{c.path.name}: {c.name}.{name} 是布尔外观参数")
            if name == "variant" and kind != f"Prop<{c.name}Variant>":
                failures.append(f"{c.path.name}: {c.name}.variant 类型 {kind}，应为 Prop<{c.name}Variant>")
            if name == "size" and kind != "Prop<Size>":
                failures.append(f"{c.path.name}: {c.name}.size 类型 {kind}，应为 Prop<Size>")
        for enum, body in ENUM.findall(c.source):
            first = re.search(r"((?:\s*(?:///.*|#\[[^\]]*\]))*)\s*([A-Z]\w*),", body)
            if not first or "#[default]" not in first[1]:
                failures.append(f"{c.path.name}: {enum} 的零值不是默认值")
    return failures


def check_lints(paths):
    failures = []
    for path in paths:
        for n, line in code(path.read_text(encoding="utf-8")):
            for kind, pattern in LINTS:
                if pattern.search(line):
                    failures.append(f"{path.name}:{n}: {kind}: {line.strip()}")
    return failures


def source_files():
    return [p for p in sorted(CRATES.glob("*/src/**/*.rs")) if p.name not in GENERATED]


def app_files():
    return [p for p in sorted([*ROOT.glob("*.tsx"), *ROOT.glob("gallery/**/*.ts*")]) if not p.name.endswith(".test.tsx")]


def run():
    catalog = json.loads(CATALOG.read_text(encoding="utf-8"))
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8")) if MANIFEST.exists() else None
    found = components()
    results = [
        Result(1, check_manifest(catalog, manifest)),
        Result(2, check_dependencies(metadata()) + check_composition(found)),
        Result(5, check_sources() + check_hardcoded([c.path for c in found])),
        Result(7, check_access(found)),
        Result(9, check_props(found)),
    ]
    results += [Result(n, [reason]) for n, reason in NOT_YET.items()]
    return sorted(results, key=lambda r: r.number), check_lints(source_files() + app_files())


def main():
    results, lints = run()
    for r in results:
        print(f"{'PASS' if not r.failures else 'FAIL'} {r.number:>2} {TITLES[r.number]}")
        for failure in r.failures:
            print(f"        {failure}")
    print(f"{'PASS' if not lints else 'FAIL'} §9 lint：布局动画、每帧写 signal、写死帧率")
    for failure in lints:
        print(f"        {failure}")
    failed = sum(1 for r in results if r.failures) + bool(lints)
    print(f"{failed} 项未通过")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
