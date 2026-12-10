import { View } from "nsh";
import { SuperChat } from "ely/media";
import { sample } from "../samples/media";

/** 2036 SuperChat: a paid message in a live chat: the amount band in a colour that grows with the sum, the sender and message, and how long it stays pinned. */
export function Demo() {
  return (
    <View class="gap-6">
      <SuperChat sender={sample.fans[0]} amount="$5.00" message={sample.paid_messages[0]} level={1} pinned={0.8} />
      <SuperChat sender={sample.fans[1]} amount="$100.00" message={sample.paid_messages[1]} level={3} pinned={0.3} variant="row" />
    </View>
  );
}
