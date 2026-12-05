import { signal, View } from "nsh";
import { PinInput } from "ely-nsh";

export default function PinInputs() {
  const value = signal("");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <PinInput label="PIN" length={4} value={value()} onChange={({ value: v }) => value.set(v)} />
    </View>
  );
}
