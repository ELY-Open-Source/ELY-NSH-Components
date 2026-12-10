import { View } from "nsh";
import { ReplyQuote } from "ely/social";
import { sample } from "../samples/social";

/** 1852 ReplyQuote: the message a reply answers, quoted on a rail above it with its author, and a key that jumps to the original or clears it while writing. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReplyQuote author={sample.chat_names[1]} quote={sample.short_message} />
      <ReplyQuote author={sample.chat_names[2]} quote={sample.long_message} variant="mark" />
    </View>
  );
}
