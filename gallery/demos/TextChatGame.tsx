import { View } from "nsh";
import { TextChatGame } from "ely/game";
import { sample } from "../samples/game";

/** 2139 TextChatGame: chat in a match: all, team and party channels, the messages with system lines for game events, and a line to write in. */
export function Demo() {
  return (
    <View class="gap-6">
      <TextChatGame authors={sample.chat_authors} messages={sample.chat_messages} times={sample.chat_times} me={sample.players[0]} />
      <TextChatGame authors={sample.chat_authors} messages={sample.chat_messages} times={sample.chat_times} me={sample.players[0]} variant="bubbles" />
    </View>
  );
}
