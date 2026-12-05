import { signal, View } from "nsh";
import { Switch } from "ely-nsh";

export default function SwitchDemo() {
  const v = signal(false);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Switch label="Phantom power" checked={v()} onChange={({ checked }) => v.set(checked)} />
    </View>
  );
}
