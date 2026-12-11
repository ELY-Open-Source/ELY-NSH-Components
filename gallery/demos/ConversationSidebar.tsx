import { View } from "nsh";
import { ConversationSidebar } from "ely/ai";
import { sample } from "../samples/ai";

/** 2536 ConversationSidebar: the list of past conversations: a key for a new one, a search, and the conversations under today, yesterday and earlier. */
export function Demo() {
  return (
    <View class="gap-6">
      <ConversationSidebar rows={sample.chat_rows} counts={[3, 2, 4]} />
      <ConversationSidebar rows={sample.chat_rows} counts={[3, 2, 4]} variant="rule" />
    </View>
  );
}
