"""The components declared in the crates: number, name, props and whether they are interactive."""
import os
import re
import subprocess
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CATALOG = ROOT / "catalog" / "catalog.json"
MANIFEST = ROOT / "manifest.json"
CRATES = ROOT / "crates"
BASE_CRATE = "ely-base"
FACADE_CRATE = "ely-ui"
GENERATED = {"tokens.rs", "themes.rs"}
NSH = [os.path.join(os.environ.get("LOCALAPPDATA", ""), "nsh", "bin", "nsh"), "nsh"]
PRIMITIVES = ("canvas", "image", "input_accessory_view", "overlay", "scroll", "shader", "svg", "text", "video",
              "view", "list", "web_view", "web_view_html")

HEADER = re.compile(r"^//! (\d{4}) ([A-Z][A-Za-z0-9]*):", re.M)
COMPONENT = re.compile(r"#\[component\]\s*pub fn (\w+)\(([^)]*)\)")
PROPS = re.compile(r"pub struct (\w+)Props \{(.*?)\n\}", re.S)
FIELD = re.compile(r"^\s*pub (\w+): ([^,]+),", re.M)
LEXEMES = {
    ".rs": re.compile(r"""r(#*)"[\s\S]*?"\1|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\\n])'|(?P<comment>//[^\n]*|/\*[\s\S]*?\*/)"""),
    ".tsx": re.compile(r"""\"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'|`(?:\\.|[^`\\])*`|(?P<comment>//[^\n]*|/\*[\s\S]*?\*/)"""),
}
SNAKE = re.compile(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])")
HANDLER = re.compile(r"\.on_(?:press|long_press|key\w*|pointer_\w+|mouse_\w+|drag\w*|change|scroll)\(|(?<![\w.:])on_key\(")


@dataclass
class Component:
    number: int
    name: str
    path: Path
    source: str
    interactive: bool
    props: list = field(default_factory=list)


def snake(name):
    return SNAKE.sub("_", name).lower()


def lex(text, suffix=".rs", strings=True):
    """`text` with comments blanked, lines kept; without `strings`, the insides of string literals blanked too."""
    def blank(part):
        return re.sub(r"[^\n]", " ", part)

    def keep(m):
        if m["comment"] is not None:
            return blank(m[0])
        return m[0] if strings else m[0][0] + blank(m[0][1:-1]) + m[0][-1]

    return LEXEMES[".rs" if suffix == ".rs" else ".tsx"].sub(keep, text)


def code(text, suffix=".rs"):
    """Lines of `text` without comments, numbered from 1."""
    return list(enumerate(lex(text, suffix).splitlines(), 1))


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
    interactive = "Scope<" in component[2] or bool(HANDLER.search(lex(source)))
    return Component(int(header[1]), header[2], path, source, interactive, fields)


def source_files(root=CRATES):
    return [p for p in sorted(root.glob("*/src/**/*.rs")) if p.name not in GENERATED]


def components(root=CRATES):
    found = []
    for path in source_files(root):
        if component := parse(path, path.read_text(encoding="utf-8")):
            found.append(component)
    return found


def crate_of(path):
    return path.relative_to(CRATES).parts[0]


def nsh():
    """The nsh CLI: its installer's place, else PATH."""
    for candidate in NSH:
        try:
            if subprocess.run([candidate, "--version"], capture_output=True).returncode == 0:
                return candidate
        except FileNotFoundError:
            continue
    raise FileNotFoundError("nsh CLI not found")
