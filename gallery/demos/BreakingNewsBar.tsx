import { View } from "nsh";
import { BreakingNewsBar } from "ely/media";
import { sample } from "../samples/media";

/** 1965 BreakingNewsBar: a band across the top for breaking news: a live badge, the headline, when it broke, a read key and a dismiss key. */
export function Demo() {
  return (
    <View class="gap-6">
      <BreakingNewsBar headline={sample.breaking} time="09:41" />
      <BreakingNewsBar headline={sample.breaking} time="09:41" variant="info" />
    </View>
  );
}
