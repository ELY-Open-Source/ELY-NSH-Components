import { View } from "nsh";
import { WipTracker } from "ely/industry";
import { sample } from "../samples/industry";

/** 2233 WipTracker: work in progress along the route: units at each operation as a narrowing funnel, and a count of lots waiting too long. */
export function Demo() {
  return (
    <View class="gap-6">
      <WipTracker operations={sample.operations} units={[240, 186, 152, 120, 96]} aging={3} />
      <WipTracker operations={sample.operations} units={[180, 170, 150, 144, 140]} aging={0} variant="steps" />
    </View>
  );
}
