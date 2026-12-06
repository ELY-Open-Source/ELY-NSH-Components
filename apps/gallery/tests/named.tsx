import { host, type JSX, mount, View } from "nsh";
import {
  Cascader, Checkbox, CheckboxGroup, ChipSelect, ColorSwatchPicker, Combobox, Fader, FormField, InlineEdit, Knob, ListBox,
  MaskedInput, NumberField, OtpInput, RadioGroup, Rating, ScrubbableNumber, SegmentedControl, Select, Slider, Switch,
  TagInput, TextArea, TextField, TreeSelect,
} from "ely-nsh";

// Test-only: each form control inside a FormField with no label of its own; the launch parameter `only` mounts one.
const only = host.params.only ?? null;
const opts = ["A", "B"];
const tree = [{ id: "a", label: "A", children: [{ id: "a/b", label: "B" }] }];

const CONTROLS: [string, () => JSX.Element][] = [
  ["TextField", () => <TextField />],
  ["TextArea", () => <TextArea />],
  ["MaskedInput", () => <MaskedInput pattern="####" />],
  ["OtpInput", () => <OtpInput length={4} />],
  ["TagInput", () => <TagInput value={[]} />],
  ["InlineEdit", () => <InlineEdit value="A" />],
  ["NumberField", () => <NumberField value={1} />],
  ["Select", () => <Select options={opts} value="A" />],
  ["Combobox", () => <Combobox options={opts} value={["A"]} />],
  ["Switch", () => <Switch />],
  ["Checkbox", () => <Checkbox />],
  ["CheckboxGroup", () => <CheckboxGroup options={opts} value={[]} />],
  ["RadioGroup", () => <RadioGroup options={opts} value="A" />],
  ["SegmentedControl", () => <SegmentedControl options={opts} value="A" />],
  ["ChipSelect", () => <ChipSelect options={opts} value={[]} />],
  ["ListBox", () => <ListBox options={opts} value="A" />],
  ["TreeSelect", () => <TreeSelect items={tree} value="a/b" />],
  ["Cascader", () => <Cascader items={tree} value="a/b" />],
  ["ColorSwatchPicker", () => <ColorSwatchPicker options={["#5b5e63", "#c2683a"]} names={opts} value="#5b5e63" />],
  ["Rating", () => <Rating value={2} />],
  ["Slider", () => <Slider value={50} />],
  ["Knob", () => <Knob value={50} />],
  ["Fader", () => <Fader value={50} />],
  ["ScrubbableNumber", () => <ScrubbableNumber value={50} />],
];

function Fixture() {
  return (
    <View>
      {CONTROLS.filter(([n]) => only === n).map(([n, make]) => <FormField label={`Probe ${n}`}>{make()}</FormField>)}
    </View>
  );
}

mount(Fixture);
