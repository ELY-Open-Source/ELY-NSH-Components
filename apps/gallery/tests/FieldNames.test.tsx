import { describe, open, test } from "nsh/test";

// Every form control inside a FormField with no label of its own takes the field's label as its spoken name: the group and the control both carry it.
const CONTROLS = ["TextField", "TextArea", "MaskedInput", "OtpInput", "TagInput", "InlineEdit", "NumberField", "Select", "Combobox", "Switch", "Checkbox", "CheckboxGroup", "RadioGroup", "SegmentedControl", "ChipSelect", "ListBox", "TreeSelect", "Cascader", "ColorSwatchPicker", "Rating", "Slider", "Knob", "Fader", "ScrubbableNumber"];

describe("FormField names the control inside", () => {
  for (const name of CONTROLS) {
    test(name, async () => {
      const app = await open("./named.tsx", { platform: "macos", width: 900, height: 900, host: { params: { only: name } } });
      await app.waitFor(`label:/^Probe ${name}(, |$)/ >> nth=1`);
    });
  }
});
