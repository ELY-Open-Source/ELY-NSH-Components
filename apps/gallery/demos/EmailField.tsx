import { signal, View } from "nsh";
import { EmailField } from "ely-nsh";

export default function EmailFields() {
  const value = signal("");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <EmailField label="Email" placeholder="studio@example.com" value={value()} onChange={({ value: v }) => value.set(v)} />
    </View>
  );
}
