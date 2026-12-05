import { signal, View } from "nsh";
import { ChipSelect } from "ely-nsh";

export default function ChipSelectDemo() {
  const v = signal(["Techno", "Dub"]);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <ChipSelect label="Genre" options={["Techno", "House", "Ambient", "Dub", "Jungle", "Electro"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
