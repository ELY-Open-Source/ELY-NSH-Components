import { signal, View } from "nsh";
import { FormulaInput } from "ely-nsh";

export default function FormulaInputDemo() {
  const value = signal("=SUM(B2:B6)");
  return (
    <View class="w-[360px] max-w-full">
      <FormulaInput label="Mix total" value={value()} onChange={({ value: v }) => value.set(v)} />
    </View>
  );
}
