import { View } from "nsh";
import { ReorderButton } from "ely/commerce";

/** 0656 ReorderButton: buying an order again in one press, with a menu to look it over first, and a toast saying how many lines went into the cart. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReorderButton count={4} />
      <ReorderButton count={4} variant="accent" size="large" />
    </View>
  );
}
