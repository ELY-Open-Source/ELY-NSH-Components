import { View } from "nsh";
import { SensorList } from "ely/home";
import { sample } from "../samples/home";

/** 1547 SensorList: every sensor in a table: its room, its state and its battery; a row opens the sensor. */
export function Demo() {
  return (
    <View class="gap-6">
      <SensorList rows={sample.sensor_rows} />
      <SensorList rows={sample.sensor_rows} variant="striped" />
    </View>
  );
}
