import { View } from "nsh";
import { PermitStatus } from "ely/gov";
import { sample } from "../samples/gov";

/** 2424 PermitStatus: a permit's standing: its state in a badge, the days left of its term, its conditions, its barcode, and a renew key once it is no longer simply valid. */
export function Demo() {
  return (
    <View class="gap-6">
      <PermitStatus permit="Street vending" number="PV-30418" state={1} left={20} term={365} conditions={sample.permit_conditions} />
      <PermitStatus permit="Outdoor seating" number="OS-11902" state={0} left={210} term={365} conditions={sample.permit_conditions} variant="plate" />
    </View>
  );
}
