import { View } from "nsh";
import { CrowdDensity } from "ely/gov";
import { sample } from "../samples/gov";

/** 2496 CrowdDensity: crowd density at an event: the densest point on a dial, each area's density in bars, and a warning when an area passes the limit. */
export function Demo() {
  return (
    <View class="gap-6">
      <CrowdDensity areas={sample.crowd_areas} density={[2.1, 4.6, 3.3, 1.2]} limit={4} />
      <CrowdDensity areas={sample.crowd_areas} density={[2.1, 2.6, 3.3, 1.2]} limit={4} variant="meter" />
    </View>
  );
}
