import { signal, View } from "nsh";
import { FormField, TextField } from "ely-nsh";

export default function FormFieldDemo() {
  const v = signal("");
  return (
    <View class="w-full max-w-[480px]">
      <FormField label="Track name" hint="Max 32 characters" required>
        <TextField value={v()} onChange={({ value }) => v.set(value)} />
      </FormField>
    </View>
  );
}
