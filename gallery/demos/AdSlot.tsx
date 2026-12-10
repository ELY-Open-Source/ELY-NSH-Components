import { View } from "nsh";
import { AdSlot } from "ely/media";
import { sample } from "../samples/media";

/** 2041 AdSlot: a place for an advert: an ad tag set in a drafting frame, the advert's picture and line with its link, and a key to say why it shows or hide it. */
export function Demo() {
  return (
    <View class="gap-6">
      <AdSlot src={sample.frame} headline={sample.ad_line} advertiser={sample.advertiser} ratio={2} />
      <AdSlot src={sample.frame} headline={sample.ad_line} advertiser={sample.advertiser} ratio={1.2} variant="ruler" />
    </View>
  );
}
