import { View } from "nsh";
import { BubbleChart } from "ely-nsh";

const points = [
  [86, 4.2, 120], [96, 3.6, 340], [104, 5.1, 80], [112, 3.9, 610],
  [120, 4.4, 260], [128, 3.2, 900], [138, 6.0, 150], [150, 3.5, 420],
].map(([x, y, size]) => ({ x, y, size }));

export default function BubbleChartDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <BubbleChart label="Tracks by tempo, length" xLabel="Tempo" yLabel="Length" points={points} />
    </View>
  );
}
