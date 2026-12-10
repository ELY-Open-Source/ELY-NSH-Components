import { View } from "nsh";
import { StaffDirectory } from "ely/education";
import { sample } from "../samples/education";

/** 1018 StaffDirectory: finding a member of staff: a search, a filter by department, the staff with role and room, and the one chosen on a card with keys to message or call. */
export function Demo() {
  return (
    <View class="gap-6">
      <StaffDirectory names={sample.staff} roles={sample.staff_roles} departments={sample.staff_departments} />
      <StaffDirectory names={sample.staff} roles={sample.staff_roles} departments={sample.staff_departments} variant="hover" />
    </View>
  );
}
