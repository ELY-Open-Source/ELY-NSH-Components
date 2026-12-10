import { View } from "nsh";
import { GroupMembers } from "ely/social";
import { sample } from "../samples/social";

/** 1901 GroupMembers: a group's members by role: admins, moderators and members as sections whose heads pin while their rows pass under. */
export function Demo() {
  return (
    <View class="gap-6">
      <GroupMembers names={sample.people} roles={[2, 0, 1, 2]} />
      <GroupMembers names={sample.people} roles={[0, 2, 2, 1]} variant="rule" />
    </View>
  );
}
