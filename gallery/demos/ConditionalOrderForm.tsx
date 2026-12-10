import { View } from "nsh";
import { ConditionalOrderForm } from "ely/finance";
import { sample } from "../samples/finance";

/** 0391 ConditionalOrderForm: an order held until a condition fires: the trigger, its comparison and threshold, then the order it sends, read back as one sentence. */
export function Demo() {
  return (
    <View class="gap-6">
      <ConditionalOrderForm symbol={sample.symbol} price={189.34} />
      <ConditionalOrderForm symbol={sample.symbol} price={189.34} variant="bare" size="small" />
    </View>
  );
}
