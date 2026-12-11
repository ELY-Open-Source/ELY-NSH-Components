import { View } from "nsh";
import { CorridorTravelTime } from "ely/gov";
import { sample } from "../samples/gov";

/** 2487 CorridorTravelTime: travel times on the main corridors: each corridor's time now, usual time and delay, and the spread of today's times. */
export function Demo() {
  return (
    <View class="gap-6">
      <CorridorTravelTime corridors={sample.corridors} now={[34, 18, 27, 41]} usual={[22, 17, 25, 30]} samples={sample.corridor_samples} />
      <CorridorTravelTime corridors={sample.corridors} now={[34, 18, 27, 41]} usual={[22, 17, 25, 30]} samples={sample.corridor_samples} variant="points" />
    </View>
  );
}
