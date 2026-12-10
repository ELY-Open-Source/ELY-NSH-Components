import { View } from "nsh";
import { SponsoredLabel } from "ely/media";
import { sample } from "../samples/media";

/** 2042 SponsoredLabel: the mark that a post is paid for: a sponsored tag naming the brand, and a key whose hint says what the mark means. */
export function Demo() {
  return (
    <View class="gap-6">
      <SponsoredLabel brand={sample.brands[0]} />
      <SponsoredLabel brand={sample.brands[1]} variant="outline" size="large" />
    </View>
  );
}
