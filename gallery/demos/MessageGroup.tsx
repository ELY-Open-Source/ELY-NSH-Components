import { View } from "nsh";
import { MessageGroup } from "ely/social";
import { sample } from "../samples/social";

/** 1845 MessageGroup: a run of messages from one person: their avatar on a rail, their name and the first time, then each message, the last with its delivery mark. */
export function Demo() {
  return (
    <View class="gap-6">
      <MessageGroup author={sample.chat_names[0]} src={sample.avatar} time="09:12" messages={sample.group_messages} />
      <MessageGroup author={sample.me} time="09:14" messages={sample.reply_messages} status={3} variant="outgoing" />
    </View>
  );
}
