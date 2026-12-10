import { View } from "nsh";
import { TextMessage } from "ely/social";
import { sample } from "../samples/social";

/** 1846 TextMessage: one text message in its bubble, long ones folded to a few lines with a key to open them, and a copy key beside the time. */
export function Demo() {
  return (
    <View class="gap-6">
      <TextMessage text={sample.long_message} author={sample.chat_names[0]} time="09:20" />
      <TextMessage text={sample.short_message} time="09:21" status={2} variant="outgoing" />
    </View>
  );
}
