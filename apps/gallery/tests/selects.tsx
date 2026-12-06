import { host, type JSX, mount, signal, Text, View } from "nsh";
import {
  Cascader, ChipSelect, ColorSwatchPicker, Combobox, IconPicker, ListBox, MultiSelect, NativeSelect, RadioCard, RadioGroup,
  SegmentedControl, Select, TransferList, TreeSelect,
} from "ely-nsh";

// Test-only probes: each choice writes what it holds as `<name>=<value>`; the launch parameter `only` mounts one component, so Tab lands on it first.
const only = host.params.only ?? null;
const TREE = [
  { id: "drums", label: "Drums", children: [{ id: "kick", label: "Kick" }, { id: "snare", label: "Snare" }] },
  { id: "synths", label: "Synths", children: [{ id: "lead", label: "Lead" }, { id: "pad", label: "Pad" }] },
];

function Fixture() {
  const one = (name: string, start = "") => {
    const v = signal(start);
    return { v, read: () => `${name}=${v()}`, set: ({ value }: { value: string }) => v.set(value) };
  };
  const many = (name: string, start: string[] = []) => {
    const v = signal(start);
    return { v, read: () => `${name}=${v().join(",")}`, set: ({ value }: { value: string[] }) => v.set(value) };
  };
  const out = one("out", "Main"), rate = one("rate", "48"), meter = one("meter", "Peak"), format = one("format", "WAV");
  const division = one("division", "1/4"), track = one("track", "A"), sound = one("sound"), file = one("file");
  const color = one("color"), icon = one("icon");
  const inst = many("inst"), fx = many("fx"), genre = many("genre"), chans = many("chans", ["Bass"]);
  return (
    <View class="flex-1 gap-2 p-6">
      {[
        ["Select", () => <Select label="Output" options={["Main", "Cue", "Phones"]} value={out.v()} onChange={out.set} />],
        ["NativeSelect", () => <NativeSelect label="Rate" options={["44", "48", "96"]} value={rate.v()} onChange={rate.set} />],
        ["Combobox", () => <Combobox label="Instrument" options={["Kick", "Snare", "Bass"]} value={inst.v()} onChange={inst.set} />],
        ["MultiSelect", () => <MultiSelect label="Effects" options={["Reverb", "Delay", "Chorus"]} value={fx.v()} onChange={fx.set} />],
        ["RadioGroup", () => <RadioGroup label="Meter" options={["Peak", "RMS", "LUFS"]} value={meter.v()} onChange={meter.set} />],
        ["RadioCard", () => <RadioCard label="Format" options={["WAV", "FLAC"]} details={["48", "96"]} value={format.v()} onChange={format.set} />],
        ["SegmentedControl", () => <SegmentedControl label="Division" options={["1/4", "1/8", "1/16"]} value={division.v()} onChange={division.set} />],
        ["ChipSelect", () => <ChipSelect label="Genre" options={["Techno", "House", "Dub"]} value={genre.v()} onChange={genre.set} />],
        ["ListBox", () => <ListBox label="Track" options={["A", "B", "C"]} value={track.v()} onChange={track.set} />],
        ["Cascader", () => <Cascader label="Sound" items={TREE} value={sound.v()} onChange={sound.set} />],
        ["TreeSelect", () => <TreeSelect label="File" items={TREE} value={file.v()} onChange={file.set} />],
        ["TransferList", () => <TransferList label="Channels" options={["Kick", "Snare", "Bass"]} value={chans.v()} onChange={chans.set} />],
        ["ColorSwatchPicker", () => <ColorSwatchPicker label="Color" options={["#5b5e63", "#c2683a"]} names={["Graphite", "Orange"]} value={color.v()} onChange={color.set} />],
        ["IconPicker", () => <IconPicker label="Icon" options={["Play", "Stop"]} value={icon.v()} onChange={icon.set} />],
      ]
        .filter(([n]) => only === null || only === n)
        .map(([, make]) => (make as () => JSX.Element)())}
      {[out, rate, meter, format, division, track, sound, file, color, icon, inst, fx, genre, chans].map((p) => <Text>{p.read()}</Text>)}
    </View>
  );
}

mount(Fixture);
