import { host, type JSX, mount, signal, Text, View } from "nsh";
import { CheckCard, Checkbox, CheckboxGroup, PowerToggle, RockerSwitch, Switch, ToggleChip, TriStateCheckbox } from "ely-nsh";

// Test-only probes: each control writes what it holds as `<name>=<value>`; the launch parameter `only` mounts one component, so Tab lands on it first.
const only = host.params.only ?? null;

function Fixture() {
  const flag = (name: string) => {
    const v = signal(false);
    return { v, read: () => `${name}=${v()}`, set: ({ checked }: { checked: boolean }) => v.set(checked) };
  };
  const many = (name: string) => {
    const v = signal<string[]>([]);
    return { v, read: () => `${name}=${v().join(",")}`, set: ({ value }: { value: string[] }) => v.set(value) };
  };
  const loop = flag("loop"), solo = flag("solo"), sync = flag("sync"), rocker = flag("rocker"), power = flag("power");
  const bus = many("bus"), card = many("card"), tri = many("tri");
  return (
    <View class="flex-1 gap-2 p-6">
      {[
        ["Checkbox", () => <Checkbox label="Loop" checked={loop.v()} onChange={loop.set} />],
        ["ToggleChip", () => <ToggleChip label="Solo" checked={solo.v()} onChange={solo.set} />],
        ["CheckboxGroup", () => <CheckboxGroup label="Bus" options={["A", "B", "C"]} value={bus.v()} onChange={bus.set} />],
        ["CheckCard", () => <CheckCard label="Stems" options={["Drums", "Bass"]} details={["24", "16"]} value={card.v()} onChange={card.set} />],
        ["TriStateCheckbox", () => <TriStateCheckbox label="All" options={["X", "Y"]} value={tri.v()} onChange={tri.set} />],
        ["Switch", () => <Switch label="Sync" checked={sync.v()} onChange={sync.set} />],
        ["RockerSwitch", () => <RockerSwitch label="Rocker" checked={rocker.v()} onChange={rocker.set} />],
        ["PowerToggle", () => <PowerToggle label="Power" checked={power.v()} onChange={power.set} />],
      ]
        .filter(([n]) => only === null || only === n)
        .map(([, make]) => (make as () => JSX.Element)())}
      {[loop, solo, sync, rocker, power, bus, card, tri].map((p) => <Text>{p.read()}</Text>)}
    </View>
  );
}

mount(Fixture);
