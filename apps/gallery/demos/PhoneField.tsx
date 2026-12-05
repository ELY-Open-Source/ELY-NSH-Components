import { signal, View } from "nsh";
import { PhoneField } from "ely-nsh";

export default function PhoneFields() {
  const value = signal("");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <PhoneField label="Phone" placeholder="+1 555 0142" value={value()} onChange={({ value: v }) => value.set(v)} />
    </View>
  );
}
