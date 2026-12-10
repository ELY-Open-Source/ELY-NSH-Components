import { View } from "nsh";
import { LiveChatOverlay } from "ely/video";
import { sample } from "../samples/video";

/** 1488 LiveChatOverlay: the chat over the stream: the latest messages with their author, a chip for slow mode, and the box to write as the host. */
export function Demo() {
  return (
    <View class="gap-6">
      <LiveChatOverlay authors={sample.chat_authors} messages={sample.chat_messages} />
      <LiveChatOverlay authors={sample.chat_authors} messages={sample.chat_messages} variant="card" />
    </View>
  );
}
