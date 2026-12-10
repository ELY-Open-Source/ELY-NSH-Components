import { View } from "nsh";
import { TemperatureMap } from "ely/home";
import { sample } from "../samples/home";

/** 1568 TemperatureMap: each room's temperature against its set point on one radar, room by room around the dial. */
export function Demo() {
  return (
    <View class="gap-6">
      <TemperatureMap rooms={sample.rooms} values={sample.room_temps} />
      <TemperatureMap rooms={sample.rooms} values={sample.room_temps} variant="outline" />
    </View>
  );
}
