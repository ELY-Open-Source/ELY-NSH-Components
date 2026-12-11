import { View } from "nsh";
import { PigTracking } from "ely/energy";
import { sample } from "../samples/energy";

/** 2404 PigTracking: a pig in the line: where it is on the run past each valve and station, and when it reaches the receiver. */
export function Demo() {
  return (
    <View class="gap-6">
      <PigTracking position={42} length={120} marks={[0, 28, 60, 94]} names={sample.pig_marks} arrival={1765112400000} />
      <PigTracking position={101} length={120} marks={[0, 28, 60, 94]} names={sample.pig_marks} arrival={1765099800000} variant="rail" />
    </View>
  );
}
