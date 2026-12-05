import { signal, View } from "nsh";
import { UrlField } from "ely-nsh";

export default function UrlFields() {
  const value = signal("");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <UrlField label="Link" placeholder="https://example.com/mix" value={value()} onChange={({ value: v }) => value.set(v)} />
    </View>
  );
}
