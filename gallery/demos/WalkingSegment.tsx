import { View } from "nsh";
import { WalkingSegment } from "ely/travel";
import { sample } from "../samples/travel";

/** 1763 WalkingSegment: a walk between rides: its time, distance and climb, the climb as a small trace, and the turns in order. */
export function Demo() {
  return (
    <View class="gap-6">
      <WalkingSegment figures={sample.walk_figures} climb={sample.walk_climb} turns={sample.walk_turns} />
      <WalkingSegment figures={sample.walk_figures} climb={sample.walk_climb} turns={sample.walk_turns} variant="bars" />
    </View>
  );
}
