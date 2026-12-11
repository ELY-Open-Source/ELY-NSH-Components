import { View } from "nsh";
import { LeakDetection } from "ely/energy";
import { sample } from "../samples/energy";

/** 2402 LeakDetection: leak detection: an alarm with a key to send a patrol, the estimated leak site, and the line's mass balance over the last hours. */
export function Demo() {
  return (
    <View class="gap-6">
      <LeakDetection site={sample.leak_site} hours={sample.hours} imbalance={[0.1, 0.2, 0.1, 0.9, 1.6, 1.8, 1.7]} />
      <LeakDetection site={sample.leak_site} hours={sample.hours} imbalance={[0.1, 0.1, 0.3, 0.4, 0.6, 0.5, 0.6]} variant="warning" />
    </View>
  );
}
