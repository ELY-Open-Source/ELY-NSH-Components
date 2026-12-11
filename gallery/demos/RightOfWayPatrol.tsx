import { View } from "nsh";
import { RightOfWayPatrol } from "ely/energy";
import { sample } from "../samples/energy";

/** 2410 RightOfWayPatrol: a right-of-way patrol: photos from the walk, the findings to tick, notes, and a key to file the report. */
export function Demo() {
  return (
    <View class="gap-6">
      <RightOfWayPatrol photos={sample.patrol_photos} captions={sample.patrol_captions} />
      <RightOfWayPatrol photos={sample.patrol_photos} captions={sample.patrol_captions} variant="strip" />
    </View>
  );
}
