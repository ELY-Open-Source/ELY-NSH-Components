import { View } from "nsh";
import { Histogram } from "ely-nsh";

const values = [92, 118, 124, 131, 137, 142, 146, 151, 155, 158, 163, 167, 171, 176, 182, 188, 195, 204, 216, 231];

export default function HistogramDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <Histogram label="Take lengths" values={values} bins={6} />
    </View>
  );
}
