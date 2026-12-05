import { signal, View } from "nsh";
import { ColorSwatchPicker } from "ely-nsh";

export default function ColorSwatchPickerDemo() {
  const v = signal("#c2683a");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <ColorSwatchPicker label="Color" options={["#5b5e63", "#c2683a", "#3f6fa8", "#3c8a86", "#5b8a4a", "#b08a2e", "#7a62a8", "#a8557e"]} names={["Graphite", "Orange", "Blue", "Teal", "Green", "Amber", "Violet", "Magenta"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
