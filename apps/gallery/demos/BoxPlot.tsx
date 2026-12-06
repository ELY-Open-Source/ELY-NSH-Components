import { View } from "nsh";
import { BoxPlot } from "ely-nsh";

const groups = [
  { name: "Drums", values: [-14, -12, -11, -10, -10, -9, -8, -7, -2] },
  { name: "Bass", values: [-18, -17, -16, -15, -15, -14, -13, -12] },
  { name: "Synths", values: [-22, -20, -19, -18, -17, -16, -15, -13] },
  { name: "Vocals", values: [-16, -15, -14, -13, -13, -12, -11, -10, -24] },
];

export default function BoxPlotDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <BoxPlot label="Loudness per instrument" groups={groups} />
    </View>
  );
}
