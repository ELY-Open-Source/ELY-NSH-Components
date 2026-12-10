import { View } from "nsh";
import { ContributorManager } from "ely/media";
import { sample } from "../samples/media";

/** 2066 ContributorManager: the writers and their rights: each with avatar, role, stories this month and whether they are active, a role to change, and a key to invite one. */
export function Demo() {
  return (
    <View class="gap-6">
      <ContributorManager names={sample.editors} roles={[0, 1, 2, 2, 3]} stories={[12, 8, 21, 3, 0]} active={[0, 1, 2]} />
      <ContributorManager names={sample.editors} roles={[0, 1, 2, 2, 3]} stories={[12, 8, 21, 3, 0]} active={[0, 1, 2]} variant="round" />
    </View>
  );
}
