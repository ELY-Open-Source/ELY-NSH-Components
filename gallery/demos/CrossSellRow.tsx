import { View } from "nsh";
import { CrossSellRow } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0643 CrossSellRow: products often bought with what is in the cart, each a small thumbnail with its price and a plus key, a count of how many were added. */
export function Demo() {
  return (
    <View class="gap-6">
      <CrossSellRow names={sample.bundle} photos={sample.photos} prices={sample.prices} />
      <CrossSellRow names={sample.bundle} photos={sample.photos} prices={sample.prices} variant="film" />
    </View>
  );
}
