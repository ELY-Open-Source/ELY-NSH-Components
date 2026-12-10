import { View } from "nsh";
import { TrafficSources } from "ely/media";
import { sample } from "../samples/media";

/** 2024 TrafficSources: where viewers come from: search, suggested, external, browse and direct as a ring with the total views, and a legend that hides a source. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrafficSources sources={sample.traffic} views={[4200, 3100, 900, 1400, 600]} />
      <TrafficSources sources={sample.traffic} views={[4200, 3100, 900, 1400, 600]} variant="pie" />
    </View>
  );
}
