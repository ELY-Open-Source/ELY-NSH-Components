import { signal, View } from "nsh";
import { CheckCard } from "ely-nsh";

export default function CheckCardDemo() {
  const v = signal(["Drums"]);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <CheckCard label="Stems" options={["Drums", "Bass", "Vocals"]} details={["128 MB", "96 MB", "64 MB"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
