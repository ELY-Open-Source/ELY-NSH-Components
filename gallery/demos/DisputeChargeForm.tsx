import { View } from "nsh";
import { DisputeChargeForm } from "ely/banking";
import { sample } from "../samples/banking";

/** 0530 DisputeChargeForm: disputing a charge: the charge listed, why it is wrong, what happened in words and the receipts attached. */
export function Demo() {
  return (
    <View class="gap-6">
      <DisputeChargeForm charge={sample.dispute_charge} files={sample.dispute_files} />
      <DisputeChargeForm charge={sample.dispute_charge} files={[]} variant="bare" />
    </View>
  );
}
