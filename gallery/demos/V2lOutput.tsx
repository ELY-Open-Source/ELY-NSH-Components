import { View } from "nsh";
import { V2lOutput } from "ely/car";

/** 1704 V2lOutput: powering things from the car: a power key, the floor the battery stops at, and the power going out now. */
export function Demo() {
  return (
    <View class="gap-6">
      <V2lOutput checked floor={30} power={1.8} />
      <V2lOutput floor={50} power={0} variant="steps" />
    </View>
  );
}
