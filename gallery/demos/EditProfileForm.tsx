import { View } from "nsh";
import { EditProfileForm } from "ely/social";
import { sample } from "../samples/social";

/** 1889 EditProfileForm: the form that edits a profile: name, handle, a bio with its count, and a website, with save and reset keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <EditProfileForm name={sample.people[0]} handle={sample.handles[0]} bio={sample.bio} website={sample.website} />
      <EditProfileForm name="" handle={sample.handles[1]} bio="" website="" variant="bare" />
    </View>
  );
}
