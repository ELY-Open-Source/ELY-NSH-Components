import { signal, View } from "nsh";
import { SearchField } from "ely-nsh";

export default function SearchFields() {
  const value = signal("");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <SearchField label="Search" placeholder="Kick 909" value={value()} onChange={({ value: v }) => value.set(v)} />
    </View>
  );
}
