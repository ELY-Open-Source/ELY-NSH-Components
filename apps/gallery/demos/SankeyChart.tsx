import { View } from "nsh";
import { SankeyChart } from "ely-nsh";

const nodes = ["Kick", "Snare", "Synth", "Drum bus", "Music bus", "Main out"];
const flows = [
  { from: 0, to: 3, value: 6 },
  { from: 1, to: 3, value: 4 },
  { from: 2, to: 4, value: 5 },
  { from: 3, to: 5, value: 10 },
  { from: 4, to: 5, value: 5 },
];

export default function SankeyChartDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <SankeyChart label="Signal routing" nodes={nodes} flows={flows} />
    </View>
  );
}
