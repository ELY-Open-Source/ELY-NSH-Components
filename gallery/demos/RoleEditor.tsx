import { View } from "nsh";
import { RoleEditor } from "ely/saas";
import { sample } from "../samples/saas";

/** 1085 RoleEditor: one role's definition: its name edited in place, what it is for, and the permissions it grants ticked by area, saved with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <RoleEditor name={sample.roles[1]} permissions={sample.permissions} areas={sample.permission_areas} granted={[0, 1, 3]} />
      <RoleEditor name={sample.roles[2]} permissions={sample.permissions} areas={sample.permission_areas} granted={[0]} variant="card" />
    </View>
  );
}
