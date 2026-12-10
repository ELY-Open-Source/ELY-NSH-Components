import { View } from "nsh";
import { LaneKeepVisual } from "ely/car";
import { sample } from "../samples/car";

/** 1623 LaneKeepVisual: lane keeping: a lamp for each lane line seen, the car's drift from the lane centre as a trace, and what the assist is doing. */
export function Demo() {
  return (
    <View class="gap-6">
      <LaneKeepVisual lanes={3} drift={sample.lane_drift} />
      <LaneKeepVisual lanes={1} drift={sample.lane_drift} variant="bars" />
    </View>
  );
}
