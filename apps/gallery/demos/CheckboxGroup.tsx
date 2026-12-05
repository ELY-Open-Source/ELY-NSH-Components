import { signal, View } from "nsh";
import { CheckboxGroup } from "ely-nsh";

export default function CheckboxGroupDemo() {
  const v = signal(["Kick", "Bass"]);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <CheckboxGroup label="Channels" options={["Kick", "Snare", "Bass", "Lead"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
