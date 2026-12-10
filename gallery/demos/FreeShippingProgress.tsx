import { View } from "nsh";
import { FreeShippingProgress } from "ely/commerce";

/** 0631 FreeShippingProgress: how far the cart is from free shipping as a filling bar, with what is left to add, turning to an unlocked note once it is there. */
export function Demo() {
  return (
    <View class="gap-6">
      <FreeShippingProgress subtotal={52} threshold={75} currency="USD" />
      <FreeShippingProgress subtotal={90} threshold={75} currency="USD" variant="cells" size="large" />
    </View>
  );
}
