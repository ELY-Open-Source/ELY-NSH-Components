import { View } from "nsh";
import { LoadForecast } from "ely/energy";
import { sample } from "../samples/energy";

/** 2302 LoadForecast: the load forecast: the peak in a window, and the forecast against the actual load hour by hour. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoadForecast peak="8420" hours={sample.hours} forecast={[5900, 6100, 7300, 8100, 8420, 7900, 6800]} actual={[5850, 6180, 7240, 8010]} />
      <LoadForecast peak="7960" hours={sample.hours} forecast={[5600, 5900, 6900, 7700, 7960, 7400, 6500]} actual={[5640, 5880, 6950]} variant="area" />
    </View>
  );
}
