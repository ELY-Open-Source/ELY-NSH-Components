import { View } from "nsh";
import { VolumeForecast } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0811 VolumeForecast: shipment volume for the days ahead as bars, lifted or lowered by a growth assumption on a knob, with the total and the busiest day as readings. */
export function Demo() {
  return (
    <View class="gap-6">
      <VolumeForecast days={sample.days} base={[4200, 4600, 4100, 5200, 6100, 2300, 900]} />
      <VolumeForecast days={sample.days} base={[4200, 4600, 4100, 5200, 6100, 2300, 900]} variant="inverse" />
    </View>
  );
}
