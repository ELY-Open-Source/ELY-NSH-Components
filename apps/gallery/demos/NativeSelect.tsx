import { signal, View } from "nsh";
import { NativeSelect } from "ely-nsh";

export default function NativeSelectDemo() {
  const v = signal("48 kHz");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <NativeSelect label="Sample rate" options={["44.1 kHz", "48 kHz", "88.2 kHz", "96 kHz"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
