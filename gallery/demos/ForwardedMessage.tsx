import { View } from "nsh";
import { ForwardedMessage } from "ely/social";
import { sample } from "../samples/social";

/** 1853 ForwardedMessage: a message passed on from another chat: a forwarded tag with where it came from, the original author and text on a frame, and how many times it has travelled. */
export function Demo() {
  return (
    <View class="gap-6">
      <ForwardedMessage origin={sample.group_name} author={sample.chat_names[2]} text={sample.short_message} hops={1} />
      <ForwardedMessage origin={sample.group_name} author={sample.chat_names[3]} text={sample.long_message} hops={6} variant="ruler" />
    </View>
  );
}
