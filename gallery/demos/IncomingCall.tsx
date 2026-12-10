import { View } from "nsh";
import { IncomingCall } from "ely/social";
import { sample } from "../samples/social";

/** 1919 IncomingCall: a call coming in: the caller's avatar set large, their name, voice or video, a ringing mark, and decline, reply-by-message and accept keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <IncomingCall name={sample.people[0]} src={sample.avatar} kind={1} />
      <IncomingCall name={sample.people[1]} kind={0} variant="square" />
    </View>
  );
}
