import { View } from "nsh";
import { TravelInsurance } from "ely/travel";
import { sample } from "../samples/travel";

/** 1837 TravelInsurance: the trip's insurance: the policy and dates on an ink card, what is covered up to what in a table, a key to claim, and where to get help. */
export function Demo() {
  return (
    <View class="gap-6">
      <TravelInsurance policy={sample.insurance_policy} valid={sample.insurance_valid} rows={sample.insurance_rows} />
      <TravelInsurance policy={sample.insurance_policy} valid={sample.insurance_valid} rows={sample.insurance_rows} variant="striped" />
    </View>
  );
}
