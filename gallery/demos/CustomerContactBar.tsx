import { View } from "nsh";
import { CustomerContactBar } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0789 CustomerContactBar: reaching the recipient from the road: their face and name, when they were last reached, and keys to call, text or ask the depot to. */
export function Demo() {
  return (
    <View class="gap-6">
      <CustomerContactBar name={sample.recipient} photo={sample.photos[4]} last={Date.now() - 12 * 60e3} />
      <CustomerContactBar name={sample.recipient} photo="" last={0} variant="primary" />
    </View>
  );
}
