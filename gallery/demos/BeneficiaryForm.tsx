import { View } from "nsh";
import { BeneficiaryForm } from "ely/finance";

/** 0464 BeneficiaryForm: a beneficiary: name, relationship, birth date and share of the account, the share checked against what is left. */
export function Demo() {
  return (
    <View class="gap-6">
      <BeneficiaryForm left={60} />
      <BeneficiaryForm left={100} variant="bare" size="small" />
    </View>
  );
}
