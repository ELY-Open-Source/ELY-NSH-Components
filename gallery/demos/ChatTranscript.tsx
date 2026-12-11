import { View } from "nsh";
import { ChatTranscript } from "ely/ai";
import { sample } from "../samples/ai";

/** 2527 ChatTranscript: a conversation with an agent: the thread's title with its message count, the messages under a day rule with your own on the right, and who is writing now. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChatTranscript title={sample.chat_title} authors={sample.chat_authors} messages={sample.chat_messages} times={sample.chat_times} me={sample.chat_me} typing={sample.chat_typing} />
      <ChatTranscript title={sample.chat_title} authors={sample.chat_authors} messages={sample.chat_messages} times={sample.chat_times} me={sample.chat_me} variant="log" />
    </View>
  );
}
