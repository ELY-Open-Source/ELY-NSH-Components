import { signal, View } from "nsh";
import { Checkbox } from "ely-nsh";

export default function CheckboxDemo() {
  const v = signal(true);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Checkbox label="Normalize on export" checked={v()} onChange={({ checked }) => v.set(checked)} />
    </View>
  );
}
