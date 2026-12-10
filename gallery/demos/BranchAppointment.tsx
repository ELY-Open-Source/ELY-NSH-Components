import { View } from "nsh";
import { BranchAppointment } from "ely/banking";
import { sample } from "../samples/banking";

/** 0587 BranchAppointment: booking a branch visit: the branch, what it is about, the day and a time within opening hours, and a note for the staff. */
export function Demo() {
  return (
    <View class="gap-6">
      <BranchAppointment branches={sample.branches} hours={["09:00", "17:00"]} />
      <BranchAppointment branches={sample.branches} hours={["10:00", "16:00"]} variant="bare" size="small" />
    </View>
  );
}
