import { View } from "nsh";
import { FlashDealStrip } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0682 FlashDealStrip: today's deals run along a dot-matrix strip one after another, the time left beside it, a key opening the deal on show. */
export function Demo() {
  return (
    <View class="gap-6">
      <FlashDealStrip deals={sample.deals} ends={Date.now() + 9 * 3600e3} />
      <FlashDealStrip deals={sample.deals} ends={Date.now() + 9 * 3600e3} variant="paper" />
    </View>
  );
}
