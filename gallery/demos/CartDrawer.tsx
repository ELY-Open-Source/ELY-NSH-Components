import { View } from "nsh";
import { CartDrawer } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0627 CartDrawer: the cart pulled out from the edge: its lines with quantity and amount, each removable, the subtotal and a checkout key at the foot; a counted key opens it. */
export function Demo() {
  return (
    <View class="gap-6">
      <CartDrawer names={sample.products} quantities={[1, 2, 1, 3]} prices={[49, 320, 24, 12]} currency="USD" />
      <CartDrawer names={sample.products} quantities={[1, 2, 1, 3]} prices={[49, 320, 24, 12]} currency="USD" variant="bottom" />
    </View>
  );
}
