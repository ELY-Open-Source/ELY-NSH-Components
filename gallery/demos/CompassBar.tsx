import { View } from "nsh";
import { CompassBar } from "ely/game";
import { sample } from "../samples/game";

/** 2077 CompassBar: the heading as a strip from 0 to 360 with goals marked on it, the point of the compass, and the bearing in degrees. */
export function Demo() {
  return (
    <View class="gap-6">
      <CompassBar heading={92} bearings={[40, 140, 300]} goals={sample.goals} />
      <CompassBar heading={315} bearings={[40, 140, 300]} goals={sample.goals} variant="stops" />
    </View>
  );
}
