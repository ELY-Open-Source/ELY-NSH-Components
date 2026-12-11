import { View } from "nsh";
import { SpeedCamera } from "ely/gov";
import { sample } from "../samples/gov";

/** 2481 SpeedCamera: a speed camera: the last speed on a dial against the limit, speeds by hour as boxes, and the latest captures. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpeedCamera camera="Ring Rd km 7" limit={60} speed={74} hours={sample.hours} speeds={sample.hour_speeds} captures={sample.captures} />
      <SpeedCamera camera="School Ln" limit={30} speed={28} hours={sample.hours} speeds={sample.hour_speeds} captures={sample.captures} variant="ink" />
    </View>
  );
}
