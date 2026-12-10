import { View } from "nsh";
import { SaveForLaterList } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0641 SaveForLaterList: products set aside from the cart, each with its price, a key to move it back into the cart and one to drop it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SaveForLaterList names={sample.products} prices={sample.prices} />
      <SaveForLaterList names={sample.products} prices={sample.prices} variant="inset" />
    </View>
  );
}
