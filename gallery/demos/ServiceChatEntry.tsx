import { View } from "nsh";
import { ServiceChatEntry } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0659 ServiceChatEntry: the way into a chat with the shop: a key with a lamp for whether anyone is on, the wait, and a popover of topics to start from. */
export function Demo() {
  return (
    <View class="gap-6">
      <ServiceChatEntry agents={4} wait={sample.chat_wait} topics={sample.chat_topics} />
      <ServiceChatEntry agents={0} wait={sample.chat_wait} topics={sample.chat_topics} variant="ink" />
    </View>
  );
}
