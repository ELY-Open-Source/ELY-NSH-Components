import { View } from "nsh";
import { CallScreen } from "ely/car";
import { sample } from "../samples/car";

/** 1665 CallScreen: a call in the car: who it is with, how long it has run, and the call keys with the red end key. */
export function Demo() {
  return (
    <View class="gap-6">
      <CallScreen name={sample.caller} number={sample.caller_number} duration="02:14" />
      <CallScreen name={sample.caller} number={sample.caller_number} duration="00:09" variant="floating" />
    </View>
  );
}
