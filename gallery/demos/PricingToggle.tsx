import { View } from "nsh";
import { PricingToggle } from "ely/media";

/** 2050 PricingToggle: switching between monthly and yearly prices: the two choices, the yearly saving tagged, and the price that follows the choice. */
export function Demo() {
  return (
    <View class="gap-6">
      <PricingToggle monthly={9.99} yearly={95.88} currency="USD" />
      <PricingToggle monthly={4} yearly={40} currency="EUR" variant="outline" />
    </View>
  );
}
