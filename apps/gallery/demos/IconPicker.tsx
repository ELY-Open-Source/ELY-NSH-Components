import { signal, View } from "nsh";
import { IconPicker } from "ely-nsh";

export default function IconPickerDemo() {
  const v = signal("Play");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <IconPicker label="Icon" options={["Play", "Pause", "Stop", "Record", "Search", "Plus", "Minus", "Check", "Copy", "More", "Eye", "Close"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
