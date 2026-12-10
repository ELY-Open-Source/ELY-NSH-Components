import { View } from "nsh";
import { GeoDistribution } from "ely/saas";
import { sample } from "../samples/saas";

/** 1081 GeoDistribution: where users are: countries as tiles sized by their count, or the same as a ranked table, switched by a strip. */
export function Demo() {
  return (
    <View class="gap-6">
      <GeoDistribution regions={sample.regions} values={sample.region_values} unit={sample.funnel_unit} />
      <GeoDistribution regions={sample.regions} values={sample.region_values} unit={sample.funnel_unit} variant="outline" />
    </View>
  );
}
