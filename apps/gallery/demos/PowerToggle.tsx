import { signal, View } from "nsh";
import { PowerToggle } from "ely-nsh";

export default function PowerToggleDemo() {
  const v = signal(false);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <PowerToggle label="Preamp" checked={v()} onChange={({ checked }) => v.set(checked)} />
    </View>
  );
}
