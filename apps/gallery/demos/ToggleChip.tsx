import { signal, View } from "nsh";
import { ToggleChip } from "ely-nsh";

export default function ToggleChipDemo() {
  const v = signal(false);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <ToggleChip label="Solo" checked={v()} onChange={({ checked }) => v.set(checked)} />
    </View>
  );
}
