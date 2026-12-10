import { View } from "nsh";
import { ChatList } from "ely/social";
import { sample } from "../samples/social";

/** 1843 ChatList: the chats under a title with a new-chat key: each name, last line and time, unread counts and pinned and muted marks. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChatList names={sample.chat_names} previews={sample.chat_previews} times={sample.chat_times} unread={[2, 0, 5, 0, 0]} marks={[1, 0, 0, 2, 0]} />
      <ChatList names={sample.chat_names} previews={sample.chat_previews} times={sample.chat_times} unread={[0, 1, 0, 0, 3]} marks={[0, 0, 0, 0, 0]} variant="dense" />
    </View>
  );
}
