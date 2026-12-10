import { View } from "nsh";
import { SamplerZones } from "ely/audio";
import { sample } from "../samples/audio";

/** 1322 SamplerZones: the samples mapped across a sampler's keys: a table of zones with their sample, key range and root, and a keyboard to audition them. */
export function Demo() {
  return (
    <View class="gap-6">
      <SamplerZones samples={sample.zone_samples} lows={sample.zone_lows} highs={sample.zone_highs} roots={sample.zone_roots} />
      <SamplerZones samples={sample.zone_samples} lows={sample.zone_lows} highs={sample.zone_highs} roots={sample.zone_roots} variant="striped" />
    </View>
  );
}
