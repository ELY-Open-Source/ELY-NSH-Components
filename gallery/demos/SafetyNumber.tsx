import { View } from "nsh";
import { SafetyNumber } from "ely/social";
import { sample } from "../samples/social";

/** 1942 SafetyNumber: the safety number two people compare: a code to scan, the sixty digits in twelve groups of five, a verified switch and a scan key. */
export function Demo() {
  return (
    <View class="gap-6">
      <SafetyNumber name={sample.people[1]} number={sample.safety_number} verified={false} />
      <SafetyNumber name={sample.people[2]} number={sample.safety_number} verified={true} variant="accent" />
    </View>
  );
}
