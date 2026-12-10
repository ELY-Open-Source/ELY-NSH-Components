import { View } from "nsh";
import { CopayEstimator } from "ely/medical";
import { sample } from "../samples/medical";

/** 0827 CopayEstimator: what a service will cost the patient: a service picked, the part that falls on the deductible still left, the coinsurance share on the rest, and the total. */
export function Demo() {
  return (
    <View class="gap-6">
      <CopayEstimator services={sample.services} prices={sample.service_prices} remaining={1200} share={20} currency="NOK" />
      <CopayEstimator services={sample.services} prices={sample.service_prices} remaining={0} share={20} currency="NOK" variant="card" />
    </View>
  );
}
