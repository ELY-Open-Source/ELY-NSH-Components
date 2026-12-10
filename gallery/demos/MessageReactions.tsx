import { View } from "nsh";
import { MessageReactions } from "ely/social";
import { sample } from "../samples/social";

/** 1855 MessageReactions: the reactions under a message: each emoji with its count, your own framed, an add key that opens the emoji picker, and who reacted to the one held. */
export function Demo() {
  return (
    <View class="gap-6">
      <MessageReactions emojis={sample.reactions} counts={[4, 2, 1]} mine={[0]} />
      <MessageReactions emojis={sample.reactions} counts={[9, 3, 2]} mine={[2]} variant="strip" />
    </View>
  );
}
