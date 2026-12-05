import { signal, View } from "nsh";
import { AutoGrowInput } from "ely-nsh";

export default function AutoGrowInputs() {
  const value = signal("");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <AutoGrowInput label="Message" placeholder="Note to the mixer" value={value()} onChange={({ value: v }) => value.set(v)} />
    </View>
  );
}
