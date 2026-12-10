import { View } from "nsh";
import { FlashSaleCountdown } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0665 FlashSaleCountdown: a flash sale: segments counting down to its end, the deal price over the old one, a bar of how much has been claimed and a buy key. */
export function Demo() {
  return (
    <View class="gap-6">
      <FlashSaleCountdown ends={Date.now() + 5 * 3600e3} claimed={0.62} price={sample.prices[2]} was={sample.was[2]} />
      <FlashSaleCountdown ends={Date.now() + 40 * 60e3} claimed={0.91} price={sample.prices[2]} was={sample.was[2]} variant="inline" size="large" />
    </View>
  );
}
