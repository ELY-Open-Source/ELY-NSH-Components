import { View } from "nsh";
import { MutualFriends } from "ely/social";
import { sample } from "../samples/social";

/** 1888 MutualFriends: the friends two people share: a sentence naming the first few with the rest counted, their avatars, and a key that opens the full list in a drawer. */
export function Demo() {
  return (
    <View class="gap-6">
      <MutualFriends names={sample.people} />
      <MutualFriends names={[sample.people[0]]} variant="row" />
    </View>
  );
}
