import { View } from "nsh";
import { PermissionMatrix } from "ely/saas";
import { sample } from "../samples/saas";

/** 1086 PermissionMatrix: which role may do what: permissions down the side, roles across the top, and a tick box where each meets, all changed in place. */
export function Demo() {
  return (
    <View class="gap-6">
      <PermissionMatrix roles={sample.roles} permissions={sample.permissions} grants={sample.grants} />
      <PermissionMatrix roles={sample.roles} permissions={sample.permissions} grants={sample.grants} variant="ruled" />
    </View>
  );
}
