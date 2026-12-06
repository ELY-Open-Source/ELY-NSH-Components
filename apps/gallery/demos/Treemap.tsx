import { View } from "nsh";
import { Treemap } from "ely-nsh";

const items = [
  { name: "Drums", value: 48 },
  { name: "Synths", value: 36 },
  { name: "Vocals", value: 22 },
  { name: "Bass", value: 14 },
  { name: "Samples", value: 30 },
  { name: "Mixdowns", value: 18 },
];

export default function TreemapDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <Treemap label="Storage by project" items={items} />
    </View>
  );
}
