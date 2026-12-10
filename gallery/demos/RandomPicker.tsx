import { View } from "nsh";
import { RandomPicker } from "ely/education";
import { sample } from "../samples/education";

/** 0962 RandomPicker: picking a student at random: the class on a wheel, a key that spins it, the name it lands on large, and a switch that leaves out anyone already picked. */
export function Demo() {
  return (
    <View class="gap-6">
      <RandomPicker names={sample.class_names} />
      <RandomPicker names={sample.class_names} variant="flat" />
    </View>
  );
}
