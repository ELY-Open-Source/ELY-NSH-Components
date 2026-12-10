import { View } from "nsh";
import { AiChatSidebar } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1270 AiChatSidebar: an AI assistant beside the code: the conversation, chips for the files to share as context, and a box to write and send. */
export function Demo() {
  return (
    <View class="gap-6">
      <AiChatSidebar authors={sample.ai_authors} messages={sample.ai_messages} times={sample.ai_times} me="you" files={sample.open_files} />
      <AiChatSidebar authors={sample.ai_authors} messages={sample.ai_messages} times={sample.ai_times} me="you" files={sample.open_files} variant="log" />
    </View>
  );
}
