import { View } from "nsh";
import { MerchShelf } from "ely/media";
import { sample } from "../samples/media";

/** 2044 MerchShelf: the creator's shop: the goods in a carousel with names and prices, the one shown with its sizes, and a key to add it to the bag. */
export function Demo() {
  return (
    <View class="gap-6">
      <MerchShelf images={sample.merch} names={sample.merch_names} prices={sample.merch_prices} sizes={["S", "M", "L", "XL"]} />
      <MerchShelf images={sample.merch} names={sample.merch_names} prices={sample.merch_prices} sizes={["One size"]} variant="full" />
    </View>
  );
}
