import { View } from "nsh";
import { QuantityStepper } from "ely/commerce";

/** 0629 QuantityStepper: how many to buy, stepped between one and the per-order limit, a note lighting when the limit is reached. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuantityStepper value={1} max={5} />
      <QuantityStepper value={5} max={5} variant="spin" size="large" />
    </View>
  );
}
