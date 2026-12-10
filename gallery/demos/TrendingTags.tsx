import { View } from "nsh";
import { TrendingTags } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0619 TrendingTags: what shoppers search most right now as ranked tags, the rank on a badge and the rising ones lit; a tag runs its search. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrendingTags tags={sample.trending} rising={[1, 4]} />
      <TrendingTags tags={sample.trending} rising={[1, 4]} variant="ink" />
    </View>
  );
}
