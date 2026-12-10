import { View } from "nsh";
import { TirePressure } from "ely/car";

/** 1620 TirePressure: the four tyres from above, each with its pressure, and a line that names the low ones. */
export function Demo() {
  return (
    <View class="gap-6">
      <TirePressure pressures={[2.4, 2.4, 2.3, 2.5]} low={2.0} />
      <TirePressure pressures={[2.4, 2.4, 1.8, 2.5]} low={2.0} variant="frame" />
    </View>
  );
}
