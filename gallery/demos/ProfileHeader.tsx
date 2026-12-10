import { View } from "nsh";
import { ProfileHeader } from "ely/social";
import { sample } from "../samples/social";

/** 1881 ProfileHeader: the top of a profile: the cover picture, the avatar set large, the name and handle, a verified stamp, and follow and message keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProfileHeader name={sample.people[0]} handle={sample.handles[0]} src={sample.avatar} cover={sample.photo} verified={true} />
      <ProfileHeader name={sample.people[1]} handle={sample.handles[1]} cover="" verified={false} variant="plate" />
    </View>
  );
}
