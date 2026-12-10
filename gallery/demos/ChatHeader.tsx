import { View } from "nsh";
import { ChatHeader } from "ely/social";
import { sample } from "../samples/social";

/** 1844 ChatHeader: the top of a chat: a back key, the other side's avatar, name and status lamp, and call, video and more keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChatHeader name={sample.chat_names[0]} src={sample.avatar} presence={0} />
      <ChatHeader name={sample.chat_names[1]} presence={1} variant="round" />
    </View>
  );
}
