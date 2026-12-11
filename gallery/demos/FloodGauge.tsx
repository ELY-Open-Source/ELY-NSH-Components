import { View } from "nsh";
import { FloodGauge } from "ely/gov";
import { sample } from "../samples/gov";

/** 2458 FloodGauge: a river gauge: the water level on a dial and in digits, and the level through the day against the warning and danger lines. */
export function Demo() {
  return (
    <View class="gap-6">
      <FloodGauge station="East Bridge" level={4.82} warning={4.5} danger={5.5} history={[3.9, 4.1, 4.3, 4.6, 4.7, 4.8, 4.82]} hours={sample.hours} />
      <FloodGauge station="Mill Weir" level={2.1} warning={3} danger={4} history={[2.4, 2.3, 2.2, 2.2, 2.1, 2.1, 2.1]} hours={sample.hours} variant="meter" />
    </View>
  );
}
