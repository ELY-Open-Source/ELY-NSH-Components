import { View } from "nsh";
import { MessageReadout } from "ely/car";
import { sample } from "../samples/car";

/** 1667 MessageReadout: a message read out while driving: who sent it and what it says, and quick replies to send without typing. */
export function Demo() {
  return (
    <View class="gap-6">
      <MessageReadout text={sample.message_text} author={sample.message_author} time="08:42" />
      <MessageReadout text={sample.message_text} author={sample.message_author} time="08:42" variant="primary" />
    </View>
  );
}
