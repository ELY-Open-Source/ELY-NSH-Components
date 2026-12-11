import { View } from "nsh";
import { AccessPolicies } from "ely/ai";
import { sample } from "../samples/ai";

/** 2630 AccessPolicies: who may do what: the roles as tabs with their member counts, the permissions to tick for the role picked, and a key to save. */
export function Demo() {
  return (
    <View class="gap-6">
      <AccessPolicies roles={sample.roles} members={sample.role_members} permissions={sample.permissions} granted={sample.role_grants} />
      <AccessPolicies roles={sample.roles} members={sample.role_members} permissions={sample.permissions} granted={sample.role_grants} variant="card" />
    </View>
  );
}
