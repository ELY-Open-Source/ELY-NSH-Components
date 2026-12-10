import { View } from "nsh";
import { UsageMeter } from "ely/saas";
import { sample } from "../samples/saas";

/** 1111 UsageMeter: one metered charge: the amount used on a segment readout, a lamp bar of how much of the included amount is gone, the overage rate, and the bill this period projects to. */
export function Demo() {
  return (
    <View class="gap-6">
      <UsageMeter label={sample.meters[0]} used={84210} included={100000} unit={sample.meter_units[0]} rate={0.001} currency="USD" />
      <UsageMeter label={sample.meters[1]} used={1260} included={1000} unit={sample.meter_units[1]} rate={0.02} currency="USD" variant="lcd" />
    </View>
  );
}
