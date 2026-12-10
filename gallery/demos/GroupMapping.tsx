import { View } from "nsh";
import { GroupMapping } from "ely/saas";
import { sample } from "../samples/saas";

/** 1100 GroupMapping: identity provider groups matched to roles: a row per group with the role it grants, and a row to map another group. */
export function Demo() {
  return (
    <View class="gap-6">
      <GroupMapping groups={sample.idp_groups} roles={sample.roles} mapped={sample.group_roles} />
      <GroupMapping groups={sample.idp_groups} roles={sample.roles} mapped={sample.group_roles} variant="rail" />
    </View>
  );
}
