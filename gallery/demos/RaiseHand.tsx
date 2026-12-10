import { View } from "nsh";
import { RaiseHand } from "ely/education";
import { sample } from "../samples/education";

/** 0952 RaiseHand: hands up, in the order raised: the count on a lamp, each student with how long they have waited, a key to call on the next one, and a key to lower them all. */
export function Demo() {
  return (
    <View class="gap-6">
      <RaiseHand names={sample.hands} waits={sample.hand_waits} />
      <RaiseHand names={sample.hands} waits={sample.hand_waits} variant="index" />
    </View>
  );
}
