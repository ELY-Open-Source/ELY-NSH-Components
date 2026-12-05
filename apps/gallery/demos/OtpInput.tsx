import { signal, View } from "nsh";
import { OtpInput } from "ely-nsh";

export default function OtpInputs() {
  const value = signal("");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <OtpInput label="Code" length={6} value={value()} onChange={({ value: v }) => value.set(v)} />
    </View>
  );
}
