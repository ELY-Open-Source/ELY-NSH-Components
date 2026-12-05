import { signal, View } from "nsh";
import { RadioGroup } from "ely-nsh";

export default function RadioGroupDemo() {
  const v = signal("Peak");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <RadioGroup label="Meter" options={["Peak", "RMS", "LUFS"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
