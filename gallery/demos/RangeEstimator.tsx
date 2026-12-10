import { View } from "nsh";
import { RangeEstimator } from "ely/car";

/** 1703 RangeEstimator: what if: drag the speed and the air temperature, switch the climate, and see the range they leave. */
export function Demo() {
  return (
    <View class="gap-6">
      <RangeEstimator rated={420} />
      <RangeEstimator rated={520} variant="delta" />
    </View>
  );
}
