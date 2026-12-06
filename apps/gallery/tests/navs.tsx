import { host, type JSX, mount, signal, Text, View } from "nsh";
import {
  AppSwitcher, CommandPalette, ContextMenu, DropdownMenu, HamburgerMenu, MegaMenu, Menu, MenuBar, NavBar,
  NavigationRail, SegmentedNav, SideBar, Spotlight, StepsNav, TabBar, TableOfContents, Tabs, Toolbar, Button,
} from "ely-nsh";

// Test-only probes: each control writes what it did as `got=<value>`; the launch parameter `only` mounts one, so Tab lands on it first.
const only = host.params.only ?? null;

const entries = [
  { id: "new", label: "Probe new", shortcut: "", parent: "", disabled: false },
  { id: "export", label: "Probe export", shortcut: "", parent: "", disabled: false },
  { id: "wav", label: "Probe wav", shortcut: "", parent: "export", disabled: false },
  { id: "mp3", label: "Probe mp3", shortcut: "", parent: "export", disabled: false },
  { id: "close", label: "Probe close", shortcut: "", parent: "", disabled: false },
];
const bar = [
  { id: "file", label: "Probe file", shortcut: "", parent: "", disabled: false },
  { id: "open", label: "Probe open", shortcut: "", parent: "file", disabled: false },
  { id: "edit", label: "Probe edit", shortcut: "", parent: "", disabled: false },
  { id: "undo", label: "Probe undo", shortcut: "", parent: "edit", disabled: false },
];
const mega = [
  { id: "lib", label: "Probe library", shortcut: "", parent: "", disabled: false },
  { id: "drums", label: "Probe drums", shortcut: "", parent: "lib", disabled: false },
  { id: "kick", label: "Probe kick", shortcut: "", parent: "drums", disabled: false },
];
const e = (id: string, parent = "", disabled = false, shortcut = "") => ({ id, label: `Probe ${id}`, shortcut, parent, disabled });
const skips = [e("able"), e("blocked", "", true), e("ready")];
const leading = [e("lead", "", true), e("ready"), e("third")];
const aim = [e("branch"), e("bchild", "branch"), ...[2, 3, 4, 5, 6].map((n) => e(`b${n}`, "branch")), e("other", "", false, "⌘O"), e("ochild", "other")];
const tangled = [e("leaf", "middle"), e("middle", "top"), e("top"), e("locked", "", true), e("hidden", "locked")];
const deep = [e("deep"), e("dmid", "deep"), e("dleaf", "dmid"), e("dleaf2", "dmid"), e("dpeer", "deep"), e("plain")];
const eight = "abcdefgh".split("").map((id) => ({ id, label: `P${id}` }));
const links = [
  { href: "#mix", label: "Probe mix", group: "Probe studio" },
  { href: "#edit", label: "Probe arrange", group: "Probe studio" },
  { href: "#files", label: "Probe files", group: "Probe library" },
];

function Fixture() {
  const got = signal("none");
  const tab = signal("a");
  const step = signal(2);
  const open = signal(false);
  const app = signal("mix");
  const tabs = [{ id: "a", label: "Probe a" }, { id: "b", label: "Probe b" }, { id: "c", label: "Probe c" }];
  const select = ({ value }: { value: string }) => got.set(`select ${value}`);
  const probes: [string, () => JSX.Element][] = [
    ["Menu", () => <Menu label="Probe menu" items={entries} onSelect={select} />],
    ["MenuSkips", () => <Menu label="Probe menu" items={skips} onSelect={select} />],
    ["MenuLeading", () => <Menu label="Probe menu" items={leading} onSelect={select} />],
    ["MenuAim", () => <Menu label="Probe menu" items={aim} onSelect={select} />],
    ["MenuMove", () => {
      const drop = signal(0);
      setTimeout(() => drop.set(350), 1200);
      return <View><View style={{ height: drop() }} /><Menu label="Probe menu" items={aim} onSelect={select} /></View>;
    }],
    ["MenuDeep", () => <View style={{ gap: 200 }}><Menu label="Probe menu" items={deep} onSelect={select} /><Button label="Probe away" /></View>],
    ["SegmentedEight", () => <SegmentedNav label="Probe seg" items={eight} value={tab()} onChange={({ value }) => { tab.set(value); got.set(`tab ${value}`); }}><Text>{`Probe panel ${tab()}`}</Text></SegmentedNav>],
    ["NavBarMany", () => <NavBar title="Probe title" back="Probe a very long back label" actions={[{ id: "share", label: "Probe share" }, { id: "save", label: "Probe save" }, { id: "export", label: "Probe export" }]} onAction={({ value }) => got.set(`action ${value}`)} />],
    ["MenuBarTangled", () => <MenuBar label="Probe bar" items={tangled} onSelect={select} />],
    ["DropdownMenu", () => <DropdownMenu label="Probe dropdown" items={entries} onSelect={select} />],
    ["HamburgerMenu", () => <HamburgerMenu items={entries} onSelect={select} />],
    ["ContextMenu", () => (
      <ContextMenu label="Probe channel" items={entries} onSelect={select}>
        <View style={{ width: 240, height: 120 }}><Text>Probe area</Text></View>
      </ContextMenu>
    )],
    ["MenuBar", () => <MenuBar label="Probe bar" items={bar} onSelect={select} />],
    ["MegaMenu", () => <MegaMenu label="Probe mega" items={mega} onSelect={select} />],
    ["Tabs", () => <Tabs label="Probe tabs" items={tabs} value={tab()} onChange={({ value }) => { tab.set(value); got.set(`tab ${value}`); }}><Text>{`Probe panel ${tab()}`}</Text></Tabs>],
    ["SegmentedNav", () => <SegmentedNav label="Probe seg" items={tabs} value={tab()} onChange={({ value }) => { tab.set(value); got.set(`tab ${value}`); }}><Text>{`Probe panel ${tab()}`}</Text></SegmentedNav>],
    ["SideBar", () => <SideBar label="Probe side" items={links} value="#mix" onOpen={({ href }) => got.set(`open ${href}`)} />],
    ["NavigationRail", () => <NavigationRail label="Probe rail" items={links} value="#mix" onOpen={({ href }) => got.set(`open ${href}`)} />],
    ["TabBar", () => <TabBar label="Probe tabbar" items={links} value="#mix" onOpen={({ href }) => got.set(`open ${href}`)} />],
    ["NavBar", () => <NavBar title="Probe title" back="Probe back" actions={[{ id: "share", label: "Probe share" }, { id: "save", label: "Probe save" }]} onBack={() => got.set("back")} onAction={({ value }) => got.set(`action ${value}`)} />],
    ["NavBarPhone", () => (
      <View style={{ width: 320, alignSelf: "flex-start" }} onLayout={({ bounds }) => got.set(`bar ${Math.round(bounds.size.height)}`)}>
        <NavBar title="Probe title" back="Probe back" actions={[{ id: "share", label: "Probe share" }, { id: "save", label: "Probe save" }]} />
      </View>
    )],
    ["Toolbar", () => (
      <Toolbar label="Probe toolbar">
        <Button label="Probe cut" onPress={() => got.set("press cut")} />
        <Button label="Probe copy" onPress={() => got.set("press copy")} />
      </Toolbar>
    )],
    ["StepsNav", () => <StepsNav label="Probe steps" steps={["Probe s1", "Probe s2", "Probe s3", "Probe s4"]} current={step()} onSelect={({ value }) => { step.set(value); got.set(`step ${value}`); }} />],
    ["TableOfContents", () => <TableOfContents label="Probe toc" items={[{ href: "#a", label: "Probe intro", level: 0 }, { href: "#b", label: "Probe detail", level: 1 }]} value="#a" onOpen={({ href }) => got.set(`open ${href}`)} />],
    ["AppSwitcher", () => <AppSwitcher items={[{ id: "mix", label: "Mixer" }, { id: "seq", label: "Sequencer" }]} value={app()} onSelect={({ value }) => { app.set(value); got.set(`app ${value}`); }} />],
    ["CommandPalette", () => (
      <View>
        <Button label="Probe palette" onPress={() => open.set(true)} />
        <CommandPalette open={open()} label="Probe commands" items={[{ id: "bounce", label: "Probe bounce", group: "" }, { id: "render", label: "Probe render", group: "" }]}
          onSelect={({ value }) => { open.set(false); got.set(`select ${value}`); }} onClose={() => { open.set(false); got.set("closed"); }} />
      </View>
    )],
    ["Spotlight", () => (
      <View>
        <Button label="Probe spot" onPress={() => open.set(true)} />
        <Spotlight open={open()} label="Probe find" items={[{ id: "kick", label: "Probe kick", group: "" }]}
          onSelect={({ value }) => { open.set(false); got.set(`select ${value}`); }} onClose={() => open.set(false)} />
      </View>
    )],
  ];
  return (
    <View style={{ padding: 24, gap: 16 }}>
      {probes.filter(([name]) => !only || name === only).map(([, probe]) => probe())}
      <Text>{`got=${got()}`}</Text>
    </View>
  );
}

mount(Fixture);
