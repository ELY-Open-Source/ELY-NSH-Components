import { View } from "nsh";
import { FriendRequests } from "ely/social";
import { sample } from "../samples/social";

/** 1897 FriendRequests: the friend requests waiting: their count lit on the heading, then each person with their mutual friends and accept and decline keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <FriendRequests names={sample.people} mutual={[4, 0, 12, 1]} />
      <FriendRequests names={sample.people} mutual={[1, 2, 0, 7]} variant="plain" />
    </View>
  );
}
