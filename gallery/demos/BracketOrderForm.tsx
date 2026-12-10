import { View } from "nsh";
import { BracketOrderForm } from "ely/finance";

/** 0383 BracketOrderForm: an entry with its take-profit and stop-loss on one price slider, the risk to reward worked out below. */
export function Demo() {
  return (
    <View class="gap-6">
      <BracketOrderForm price={189.34} qty={100} />
      <BracketOrderForm price={0.6522} qty={100000} variant="bare" size="small" />
    </View>
  );
}
