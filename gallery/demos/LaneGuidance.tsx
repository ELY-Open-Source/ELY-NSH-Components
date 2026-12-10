import { View } from "nsh";
import { LaneGuidance } from "ely/car";
import { sample } from "../samples/car";

/** 1639 LaneGuidance: the lanes at the next junction, the ones to take in ink and the rest in outline, with a line that says which. */
export function Demo() {
  return (
    <View class="gap-6">
      <LaneGuidance lanes={sample.lanes} take={[1, 2]} />
      <LaneGuidance lanes={sample.lanes} take={[3]} variant="small" />
    </View>
  );
}
