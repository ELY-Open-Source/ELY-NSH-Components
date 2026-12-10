import { View } from "nsh";
import { WaitlistStatus } from "ely/education";
import { sample } from "../samples/education";

/** 1013 WaitlistStatus: a place on a course waitlist: the course, the place in line in large digits, how the place moved over recent days, the seats freed so far, and a key to leave the list after a confirm. */
export function Demo() {
  return (
    <View class="gap-6">
      <WaitlistStatus course={sample.reg_sections[0]} place={4} history={[11, 9, 9, 7, 4]} freed={sample.waitlist_freed} />
      <WaitlistStatus course={sample.reg_sections[2]} place={12} history={[14, 14, 13, 12, 12]} freed={[]} variant="lcd" />
    </View>
  );
}
