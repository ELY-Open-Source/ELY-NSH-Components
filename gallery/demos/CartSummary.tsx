import { View } from "nsh";
import { CartSummary } from "ely/commerce";

/** 0630 CartSummary: what the cart comes to: subtotal, discount, shipping and tax as rows, the total large under them, a checkout key that works while it hands off. */
export function Demo() {
  return (
    <View class="gap-6">
      <CartSummary amounts={[493, 49.3, 0, 39.44]} currency="USD" />
      <CartSummary amounts={[493, 49.3, 0, 39.44]} currency="USD" loading={true} variant="cells" />
    </View>
  );
}
