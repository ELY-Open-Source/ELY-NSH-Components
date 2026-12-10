import { View } from "nsh";
import { FriendsListGame } from "ely/game";
import { sample } from "../samples/game";

/** 2130 FriendsListGame: friends in the game's own list: a search, everyone online with what they are playing, a key to join those in a match and to invite the rest, and the offline ones below. */
export function Demo() {
  return (
    <View class="gap-6">
      <FriendsListGame names={sample.friends} playing={sample.friend_activity} joinable={[0, 2]} />
      <FriendsListGame names={sample.friends} playing={sample.friend_activity} joinable={[1]} variant="quiet" />
    </View>
  );
}
