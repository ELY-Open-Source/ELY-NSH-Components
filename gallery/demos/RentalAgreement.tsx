import { View } from "nsh";
import { RentalAgreement } from "ely/travel";
import { sample } from "../samples/travel";

/** 1780 RentalAgreement: the rental agreement: the clauses to read through, the boxes to accept, and a pad to sign on. */
export function Demo() {
  return (
    <View class="gap-6">
      <RentalAgreement clauses={sample.agreement} />
      <RentalAgreement clauses={sample.agreement} variant="ink" />
    </View>
  );
}
