import { View } from "nsh";
import { ScatterChart } from "ely-nsh";

const points = [
  [84, -11.2], [92, -9.8], [98, -8.4], [104, -9.1], [112, -7.6], [118, -6.9],
  [122, -7.8], [128, -6.2], [132, -5.4], [140, -6.0], [146, -4.8], [174, -5.1],
].map(([x, y]) => ({ x, y }));

export default function ScatterChartDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <ScatterChart label="Tempo vs loudness" xLabel="Tempo" yLabel="Loudness" points={points} />
    </View>
  );
}
