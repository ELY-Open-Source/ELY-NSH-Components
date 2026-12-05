import { View } from "nsh";
import { MonoReadout } from "ely-nsh";

export default function MonoReadoutDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <MonoReadout label="Tempo" unit="BPM" value={96.5} decimals={1} digits={3} />
    </View>
  );
}
