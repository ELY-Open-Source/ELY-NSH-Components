import { View } from "nsh";
import { RegionSelector } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1248 RegionSelector: choosing where to deploy: a switch between continents, that continent's regions with their measured latency, and a line naming the chosen region. */
export function Demo() {
  return (
    <View class="gap-6">
      <RegionSelector continents={sample.continents} regions={sample.regions} owners={sample.region_continents} latencies={sample.region_latencies} value="eu-west-1" />
      <RegionSelector continents={sample.continents} regions={sample.regions} owners={sample.region_continents} latencies={sample.region_latencies} value="eu-west-1" variant="quiet" />
    </View>
  );
}
