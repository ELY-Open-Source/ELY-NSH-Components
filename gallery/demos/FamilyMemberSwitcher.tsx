import { View } from "nsh";
import { FamilyMemberSwitcher } from "ely/medical";
import { sample } from "../samples/medical";

/** 0819 FamilyMemberSwitcher: whose records are open: the family members on the account with how each is related, the one in view marked, and their faces in a row. */
export function Demo() {
  return (
    <View class="gap-6">
      <FamilyMemberSwitcher names={sample.family} relations={sample.relations} />
      <FamilyMemberSwitcher names={sample.family} relations={sample.relations} current={1} variant="strip" />
    </View>
  );
}
