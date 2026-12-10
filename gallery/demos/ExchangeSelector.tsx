import { View } from "nsh";
import { ExchangeSelector } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0653 ExchangeSelector: swapping an item for another colour or size: the new pick on swatches and segments, what it costs or saves against the old one, confirmed with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExchangeSelector product={sample.products[2]} colors={sample.colors} sizes={sample.sizes} differences={[0, 0, 0, 4, 8]} currency="USD" />
      <ExchangeSelector product={sample.products[2]} colors={sample.colors} sizes={sample.sizes} differences={[0, 0, 0, 4, 8]} currency="USD" variant="solid" />
    </View>
  );
}
