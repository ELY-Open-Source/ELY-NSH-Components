import { signal, View } from "nsh";
import { CurrencyInput } from "ely-nsh";

export default function CurrencyInputDemo() {
  const v = signal<number | null>(250);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <CurrencyInput label="Session fee" unit="$" step={0.01} value={v()} min={0} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
