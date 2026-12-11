import { View } from "nsh";
import { IotSensorMap } from "ely/gov";
import { sample } from "../samples/gov";

/** 2440 IotSensorMap: the city's sensors on a map grid: sensor kinds to show or hide, the sensors plotted by kind, and how many are online, offline and alarming. */
export function Demo() {
  return (
    <View class="gap-6">
      <IotSensorMap kinds={sample.sensor_kinds} points={sample.sensor_points} counts={["412", "9", "3"]} />
      <IotSensorMap kinds={sample.sensor_kinds} points={sample.sensor_points} counts={["412", "9", "3"]} variant="bubble" />
    </View>
  );
}
