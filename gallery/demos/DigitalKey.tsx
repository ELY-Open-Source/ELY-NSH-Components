import { View } from "nsh";
import { DigitalKey } from "ely/car";
import { sample } from "../samples/car";

/** 1714 DigitalKey: the phone as a key: a switch to use it, the keys that open the car, and a key to add one. */
export function Demo() {
  return (
    <View class="gap-6">
      <DigitalKey checked keys={sample.keys} kinds={sample.key_kinds} />
      <DigitalKey keys={sample.keys} kinds={sample.key_kinds} variant="index" />
    </View>
  );
}
