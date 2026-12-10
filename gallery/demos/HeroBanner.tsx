import { View } from "nsh";
import { HeroBanner } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0617 HeroBanner: the home page's lead: a campaign photo across the width with its headline, a line and a key over it, the campaigns paged by dots. */
export function Demo() {
  return (
    <View class="gap-6">
      <HeroBanner images={sample.photos} titles={sample.campaigns} bodies={sample.campaign_lines} actions={sample.campaign_actions} />
      <HeroBanner images={sample.photos} titles={sample.campaigns} bodies={sample.campaign_lines} actions={sample.campaign_actions} variant="bars" />
    </View>
  );
}
