import { View } from "nsh";
import { TrafficForecast } from "ely/gov";
import { sample } from "../samples/gov";

/** 2485 TrafficForecast: a traffic forecast: how far ahead to look, the counted and forecast volume by hour, and advice on the coming peak. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrafficForecast hours={sample.hours} counted={[1200, 1800, 2400]} forecast={[1200, 1800, 2400, 2900, 2600, 1900, 1400]} peak="17:30" horizon={1} />
      <TrafficForecast hours={sample.hours} counted={[1200, 1800, 2400]} forecast={[1200, 1800, 2400, 2900, 2600, 1900, 1400]} peak="17:30" horizon={2} variant="area" />
    </View>
  );
}
