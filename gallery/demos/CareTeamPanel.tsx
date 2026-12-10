import { View } from "nsh";
import { CareTeamPanel } from "ely/medical";
import { sample } from "../samples/medical";

/** 0873 CareTeamPanel: the people caring for a patient: their faces with who is in, each with their role, and a key to message the whole team. */
export function Demo() {
  return (
    <View class="gap-6">
      <CareTeamPanel names={sample.team} roles={sample.team_roles} statuses={[0, 0, 1, 2, 3]} />
      <CareTeamPanel names={sample.team} roles={sample.team_roles} statuses={[0, 0, 1, 2, 3]} variant="roster" />
    </View>
  );
}
