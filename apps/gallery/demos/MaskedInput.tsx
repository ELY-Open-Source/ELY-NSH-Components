import { signal, View } from "nsh";
import { MaskedInput } from "ely-nsh";

export default function MaskedInputs() {
  const value = signal("");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <MaskedInput label="Session date" pattern="####-##-##" value={value()} onChange={({ value: v }) => value.set(v)} />
    </View>
  );
}
