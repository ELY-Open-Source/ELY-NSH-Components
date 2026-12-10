import { View } from "nsh";
import { CarrierScorecard } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0800 CarrierScorecard: carriers scored on on-time, damage, cost, claims and tracking as overlaid webs, and the same scores in a table that opens a carrier. */
export function Demo() {
  return (
    <View class="gap-6">
      <CarrierScorecard carriers={sample.carriers} scores={sample.carrier_scores} />
      <CarrierScorecard carriers={sample.carriers} scores={sample.carrier_scores} variant="outline" />
    </View>
  );
}
