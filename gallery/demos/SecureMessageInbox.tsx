import { View } from "nsh";
import { SecureMessageInbox } from "ely/banking";
import { sample } from "../samples/banking";

/** 0584 SecureMessageInbox: messages with the bank: threads with their last line, time and unread count, pinned ones first, a new message one key away. */
export function Demo() {
  return (
    <View class="gap-6">
      <SecureMessageInbox subjects={sample.message_subjects} previews={sample.message_previews} times={sample.message_times} unread={[2, 0, 0, 1]} marks={[1, 0, 0, 0]} />
      <SecureMessageInbox subjects={sample.message_subjects} previews={sample.message_previews} times={sample.message_times} unread={[2, 0, 0, 1]} marks={[1, 0, 2, 0]} variant="dense" />
    </View>
  );
}
