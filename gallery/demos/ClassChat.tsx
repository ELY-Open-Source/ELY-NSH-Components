import { View } from "nsh";
import { ClassChat } from "ely/education";
import { sample } from "../samples/education";

/** 0958 ClassChat: the class's chat: a switch between everyone and the teacher only, the messages with their times, who is typing, and a box to write and send. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClassChat authors={sample.chat_authors} messages={sample.chat_messages} times={sample.chat_times} me={sample.chat_me} typing={sample.chat_typing} />
      <ClassChat authors={sample.chat_authors} messages={sample.chat_messages} times={sample.chat_times} me={sample.chat_me} typing={[]} variant="log" />
    </View>
  );
}
