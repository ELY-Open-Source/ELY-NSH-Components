import { View } from "nsh";
import { FireSuppression } from "ely/energy";
import { sample } from "../samples/energy";

/** 2353 FireSuppression: fire suppression: a lamp for each detector, a rocker to arm the system, and a held key to discharge the agent. */
export function Demo() {
  return (
    <View class="gap-6">
      <FireSuppression detectors={sample.detectors} tripped={[]} checked={true} />
      <FireSuppression detectors={sample.detectors} tripped={[0, 2]} checked={true} variant="ink" />
    </View>
  );
}
