import { signal, View } from "nsh";
import { TextField } from "ely-nsh";

export default function TextFields() {
  const value = signal("");
  return (
    <View class="w-full max-w-[480px] gap-9">
      {(["small", "default", "large"] as const).map((size) => (
        <TextField label="Track name" placeholder="Night drive" size={size} value={value()} onChange={({ value: v }) => value.set(v)} />
      ))}
      <TextField label="Track name" placeholder="Night drive" disabled value="" />
    </View>
  );
}
