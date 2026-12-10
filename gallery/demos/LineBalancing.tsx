import { View } from "nsh";
import { LineBalancing } from "ely/industry";
import { sample } from "../samples/industry";

/** 2241 LineBalancing: balancing the line: each station's work content as a bar against the takt, the bottleneck named, and the balance efficiency. */
export function Demo() {
  return (
    <View class="gap-6">
      <LineBalancing stations={sample.stations} loads={[52, 57, 44, 55]} takt={58} />
      <LineBalancing stations={sample.stations} loads={[38, 61, 49, 41]} takt={58} variant="dot" />
    </View>
  );
}
