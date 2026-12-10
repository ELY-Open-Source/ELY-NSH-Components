import { View } from "nsh";
import { DoorWindowSensor } from "ely/home";
import { sample } from "../samples/home";

/** 1548 DoorWindowSensor: one door or window contact: a lamp for open or shut, how long since it changed, and its battery. */
export function Demo() {
  return (
    <View class="gap-6">
      <DoorWindowSensor name="Patio door" open changed={sample.changed_at} battery={0.6} />
      <DoorWindowSensor name="Office window" changed={sample.changed_at} battery={0.1} variant="bar" />
    </View>
  );
}
