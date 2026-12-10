import { View } from "nsh";
import { TipDriver } from "ely/travel";

/** 1742 TipDriver: a tip for the driver: set shares of the fare, a custom amount in the currency, and a key to add it. */
export function Demo() {
  return (
    <View class="gap-6">
      <TipDriver fare={18.6} value={1} />
      <TipDriver fare={42} value={3} amount={5} variant="solid" />
    </View>
  );
}
