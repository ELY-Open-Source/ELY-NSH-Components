import { View } from "nsh";
import { InsuranceInfo } from "ely/car";
import { sample } from "../samples/car";

/** 1723 InsuranceInfo: the car's insurance: the insurer, policy, cover and renewal, the policy number to copy, and a key to call the claims line. */
export function Demo() {
  return (
    <View class="gap-6">
      <InsuranceInfo details={sample.insurance_details} policy="PX-204-7781" />
      <InsuranceInfo details={sample.insurance_details} policy="PX-204-7781" variant="cells" />
    </View>
  );
}
