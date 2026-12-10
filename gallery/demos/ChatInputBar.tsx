import { View } from "nsh";
import { ChatInputBar } from "ely/social";
import { sample } from "../samples/social";

/** 1857 ChatInputBar: the line at the foot of a chat: a reply being answered, the typing line above, the message field with attach, emoji and send keys, and a hold-to-record key. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChatInputBar placeholder={sample.message_hint} typing={[sample.chat_names[0]]} max={0} />
      <ChatInputBar placeholder={sample.message_hint} typing={[]} max={500} variant="card" />
    </View>
  );
}
