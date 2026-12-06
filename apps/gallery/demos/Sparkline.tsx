import { View } from "nsh";
import { Sparkline } from "ely-nsh";

const values = [-18, -16, -17, -14, -12, -13, -11, -9, -10, -8, -9, -7];

export default function SparklineDemo() {
  return (
    <View class="w-[240px]">
      <Sparkline label="Master level trend" values={values} />
    </View>
  );
}
