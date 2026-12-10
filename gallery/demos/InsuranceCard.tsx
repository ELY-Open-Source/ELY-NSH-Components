import { View } from "nsh";
import { InsuranceCard } from "ely/medical";
import { sample } from "../samples/medical";

/** 0825 InsuranceCard: a health insurance card on screen: the insurer, the member, their member and group numbers, the member number as a barcode for the desk, and a key to copy it. */
export function Demo() {
  return (
    <View class="gap-6">
      <InsuranceCard insurer={sample.insurer} member={sample.patient} id={sample.member_id} group={sample.group_id} />
      <InsuranceCard insurer={sample.insurer} member={sample.patient} id={sample.member_id} group={sample.group_id} variant="plate" />
    </View>
  );
}
