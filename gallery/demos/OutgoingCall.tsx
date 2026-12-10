import { View } from "nsh";
import { OutgoingCall } from "ely/social";
import { sample } from "../samples/social";

/** 1920 OutgoingCall: a call going out: who is called, stops for calling, ringing and connected, and the call keys with the red end key. */
export function Demo() {
  return (
    <View class="gap-6">
      <OutgoingCall name={sample.people[1]} src={sample.avatar} stage={1} />
      <OutgoingCall name={sample.people[2]} stage={0} variant="floating" />
    </View>
  );
}
