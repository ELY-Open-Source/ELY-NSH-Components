import { View } from "nsh";
import { SystemLambda } from "ely/energy";
import { sample } from "../samples/energy";

/** 2316 SystemLambda: the system marginal price: the price now in a window, the unit that sets it, and the price for each interval in bars. */
export function Demo() {
  return (
    <View class="gap-6">
      <SystemLambda price="42.80" marginal={sample.marginal_unit} ticks={sample.hours} prices={[31.2, 33.5, 39.8, 46.1, 42.8, 38.4, 35.0]} />
      <SystemLambda price="58.15" marginal={sample.marginal_unit} ticks={sample.hours} prices={[36.0, 41.7, 52.3, 61.0, 58.2, 49.9, 44.1]} variant="lcd" />
    </View>
  );
}
