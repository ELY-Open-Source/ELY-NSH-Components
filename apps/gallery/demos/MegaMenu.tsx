import { View } from "nsh";
import { MegaMenu } from "ely-nsh";

const menus: [string, [string, string[]][]][] = [
  ["Studio", [["Record", ["Takes", "Inputs", "Click track"]], ["Mix", ["Faders", "Buses", "Sends"]], ["Master", ["Limiter", "Loudness", "Dither"]]]],
  ["Library", [["Samples", ["Kicks", "Snares", "Hats"]], ["Presets", ["Warm bus", "Tape crush", "Wide room"]]]],
];
const entry = (id: string, label: string, parent: string) => ({ id, label, shortcut: "", parent, disabled: false });
const items = menus.flatMap(([menu, columns]) => [
  entry(menu, menu, ""),
  ...columns.flatMap(([column, labels]) => [
    entry(`${menu}/${column}`, column, menu),
    ...labels.map((l) => entry(`${menu}/${column}/${l}`, l, `${menu}/${column}`)),
  ]),
]);

export default function MegaMenuDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <MegaMenu label="Navigation" items={items} />
    </View>
  );
}
