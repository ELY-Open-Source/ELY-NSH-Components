import { View } from "nsh";
import { Comparison } from "ely-nsh";

const marks: [string, boolean[]][] = [
  ["Tracks", [true, true, true]],
  ["Stems export", [false, true, true]],
  ["Cloud backup", [false, true, true]],
  ["Plugin support", [false, false, true]],
  ["Priority render", [false, false, true]],
];
const rows = marks.map(([feature, has]) => ({ feature, cells: has.map((included) => ({ included })) }));

export default function ComparisonDemo() {
  return (
    <View class="w-full max-w-[640px]">
      <Comparison label="Plans" columns={["Free", "Studio", "Pro"]} rows={rows} />
    </View>
  );
}
