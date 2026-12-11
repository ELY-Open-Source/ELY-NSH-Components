import { View } from "nsh";
import { VolunteerRoster } from "ely/gov";
import { sample } from "../samples/gov";

/** 2463 VolunteerRoster: the volunteer roster: a field to find a volunteer, the volunteers with their skill, and the chosen volunteer's card with their hours and a call key. */
export function Demo() {
  return (
    <View class="gap-6">
      <VolunteerRoster names={sample.volunteers} skills={sample.skills} hours={sample.volunteer_hours} presence={[0, 2, 1, 0, 3]} />
      <VolunteerRoster names={sample.volunteers} skills={sample.skills} hours={sample.volunteer_hours} presence={[0, 2, 1, 0, 3]} variant="hover" />
    </View>
  );
}
