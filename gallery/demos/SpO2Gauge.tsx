import { View } from "nsh";
import { SpO2Gauge } from "ely/medical";

/** 0918 SpO2Gauge: blood oxygen saturation on a dial with the pulse beside it, and a warning once it falls below the alarm level. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpO2Gauge value={97} pulse={64} alarm={90} />
      <SpO2Gauge value={88} pulse={96} alarm={90} variant="meter" size="large" />
    </View>
  );
}
