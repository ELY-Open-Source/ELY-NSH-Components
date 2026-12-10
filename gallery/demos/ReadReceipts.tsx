import { View } from "nsh";
import { ReadReceipts } from "ely/social";
import { sample } from "../samples/social";

/** 1854 ReadReceipts: who has read a message: a delivery line with ticks, the readers' avatars in a stack, and a key that lists each reader with the time. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReadReceipts readers={sample.chat_names} times={sample.read_times} total={6} />
      <ReadReceipts readers={sample.chat_names} times={sample.read_times} total={5} variant="row" />
    </View>
  );
}
