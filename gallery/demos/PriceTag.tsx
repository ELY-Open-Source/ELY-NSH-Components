import { View } from "nsh";
import { PriceTag } from "ely/game";

/** 2165 PriceTag: a price: the amount with its currency, the old price and the cut when it is discounted, and free shown in place of zero. */
export function Demo() {
  return (
    <View class="gap-6">
      <PriceTag price={14.99} was={29.99} currency="EUR" />
      <PriceTag price={0} currency="EUR" variant="outline" />
      <PriceTag price={59.99} currency="USD" size="large" />
    </View>
  );
}
