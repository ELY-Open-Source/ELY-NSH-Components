import { signal, View } from "nsh";
import { TriStateCheckbox } from "ely-nsh";

export default function TriStateCheckboxDemo() {
  const v = signal(["Main out"]);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <TriStateCheckbox label="Outputs" options={["Main out", "Monitors", "Headphones"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
