import { host, type JSX, mount, signal, Text, View, type ViewRef } from "nsh";
import { Tabs } from "nsh/base";
import { Anchor, BackButton, Breadcrumb, MenuItem, NavItem, PageDots, Pagination, SkipLink, StepIndicator, Tab } from "ely-nsh";

// Test-only probes: each control writes what it did as `<name>=<value>`; the launch parameter `only` mounts one, so Tab lands on it first.
const only = host.params.only ?? null;

function Fixture() {
  const got = signal("none"), page = signal(4), tab = signal("A"), step = signal(2), checked = signal(false);
  const probes: [string, () => JSX.Element][] = [
    ["Breadcrumb", () => <Breadcrumb items={["Probe top", "Probe mid", "Probe here"]} onSelect={({ index }) => got.set(`select ${index}`)} />],
    ["Pagination", () => <Pagination page={page()} total={12} onChange={({ page: p }) => page.set(p)} />],
    ["Tab", () => (
      <Tabs class="flex-row">
        {["A", "B", "C"].map((t) => <Tab text={`Probe ${t}`} selected={tab() === t} onPress={() => tab.set(t)} />)}
      </Tabs>
    )],
    ["NavItem", () => <NavItem text="Probe nav" href="probe" onOpen={({ href }) => got.set(`open ${href}`)} />],
    ["MenuItem", () => (
      <View>
        <MenuItem text="Probe act" shortcut="P" onSelect={() => got.set("act")} />
        <MenuItem text="Probe flag" checked={checked()} onSelect={() => checked.set(!checked())} />
      </View>
    )],
    ["Anchor", () => <Anchor text="Probe anchor" href="#probe" onOpen={({ href }) => got.set(`open ${href}`)} />],
    ["BackButton", () => <BackButton onPress={() => got.set("back")} />],
    ["StepIndicator", () => <StepIndicator count={4} current={step()} onSelect={({ step: s }) => step.set(s)} />],
    ["PageDots", () => <PageDots count={5} current={step()} onSelect={({ step: s }) => step.set(s)} />],
    ["TabNarrow", () => (
      <View style={{ alignSelf: "flex-start" }} onLayout={({ bounds }) => got.set(`tab ${Math.round(bounds.size.width)}x${Math.round(bounds.size.height)}`)}>
        <Tab text="I" size="small" />
      </View>
    )],
    ["StepFive", () => (
      <View style={{ width: 320 }}>
        <View style={{ alignSelf: "flex-start", maxWidth: 320 }} onLayout={({ bounds }) => got.set(`steps ${Math.round(bounds.size.width)}`)}>
          <StepIndicator count={5} current={2} />
        </View>
      </View>
    )],
    ["MenuNarrow", () => (
      <View style={{ alignSelf: "flex-start" }} onLayout={({ bounds }) => got.set(`menu ${Math.round(bounds.size.width)}x${Math.round(bounds.size.height)}`)}>
        <MenuItem text="I" size="small" />
      </View>
    )],
    ["StepZero", () => <StepIndicator count={0} current={1} />],
    ["PageOver", () => <Pagination page={9} total={3} onChange={({ page: p }) => got.set(`page ${p}`)} />],
    ["SkipLink", () => {
      let main: ViewRef | undefined;
      return (
        <View style={{ height: 120 }}>
          <SkipLink text="Probe skip" href="#main" onOpen={({ href }) => { got.set(`open ${href}`); main?.focus(); }} />
          <View ref={(r) => (main = r)} accessibilityLabel="Probe main" onPress={() => {}} onFocus={() => got.set("focus main")} style={{ marginTop: 80, height: 24, width: 120 }} />
        </View>
      );
    }],
  ];
  return (
    <View>
      {probes.filter(([n]) => only === null || only === n).map(([, make]) => make())}
      <Text>{`got=${got()}`}</Text>
      <Text>{`page=${page()}`}</Text>
      <Text>{`tab=${tab()}`}</Text>
      <Text>{`step=${step()}`}</Text>
      <Text>{`checked=${checked()}`}</Text>
    </View>
  );
}

mount(Fixture);
