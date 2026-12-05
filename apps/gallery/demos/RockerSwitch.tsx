import { signal, View } from "nsh";
import { RockerSwitch } from "ely-nsh";

export default function RockerSwitchDemo() {
  const v = signal(true);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <RockerSwitch label="Mic input" checked={v()} onChange={({ checked }) => v.set(checked)} />
    </View>
  );
}
