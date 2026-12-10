import { View } from "nsh";
import { FamilyMembers } from "ely/home";
import { sample } from "../samples/home";

/** 1533 FamilyMembers: the people in the home: their faces in a row, each with a role, and a key to invite someone. */
export function Demo() {
  return (
    <View class="gap-6">
      <FamilyMembers names={sample.members} roles={sample.member_roles} />
      <FamilyMembers names={sample.members} roles={sample.member_roles} variant="index" />
    </View>
  );
}
