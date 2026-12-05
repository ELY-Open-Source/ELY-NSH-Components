import { signal, View } from "nsh";
import { PasswordField } from "ely-nsh";

export default function PasswordFields() {
  const value = signal("");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <PasswordField label="Password" value={value()} onChange={({ value: v }) => value.set(v)} />
    </View>
  );
}
