import { View } from "nsh";
import { PinnedMessage } from "ely/social";
import { sample } from "../samples/social";

/** 1860 PinnedMessage: the pinned messages at the top of a chat: a pin, which of them is shown, its author and line, a press that steps to the next, and an unpin key. */
export function Demo() {
  return (
    <View class="gap-6">
      <PinnedMessage authors={sample.chat_names} messages={sample.pinned} />
      <PinnedMessage authors={sample.chat_names} messages={sample.pinned} variant="rail" />
    </View>
  );
}
