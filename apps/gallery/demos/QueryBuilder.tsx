import { signal, View } from "nsh";
import { QueryBuilder } from "ely-nsh";

export default function QueryBuilderDemo() {
  const v = signal(["Tempo", "greater", "120", "Key", "equals", "Am"]);
  const mode = signal<"all" | "any">("all");
  return (
    <View class="w-full max-w-[720px]">
      <QueryBuilder
        label="Track conditions"
        fields={["Track", "Tempo", "Key"]}
        value={v()}
        mode={mode()}
        onChange={({ value }) => v.set(value)}
        onMode={({ mode: m }) => mode.set(m)}
      />
    </View>
  );
}
