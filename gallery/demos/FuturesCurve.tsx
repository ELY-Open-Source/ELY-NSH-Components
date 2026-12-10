import { View } from "nsh";
import { FuturesCurve } from "ely/finance";
import { sample } from "../samples/finance";

/** 0374 FuturesCurve: settlement prices across contract months as a term structure, contango or backwardation named on a badge. */
export function Demo() {
  return (
    <View class="gap-6">
      <FuturesCurve contract={sample.future} months={sample.contract_months} prices={[71.2, 71.6, 71.9, 72.1, 72.2, 72.4]} prior={[70.8, 71.3, 71.7, 71.9, 72.1, 72.2]} />
      <FuturesCurve contract={sample.future} months={sample.contract_months} prices={[74.1, 73.2, 72.6, 72.0, 71.7, 71.5]} prior={[73.6, 73.0, 72.4, 71.9, 71.6, 71.4]} variant="area" />
    </View>
  );
}
