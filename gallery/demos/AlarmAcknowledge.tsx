import { View } from "nsh";
import { AlarmAcknowledge } from "ely/industry";
import { sample } from "../samples/industry";

/** 2263 AlarmAcknowledge: acknowledging alarms: how many wait, each alarm with when it came in to tick, a comment, and a key held to acknowledge the ticked ones. */
export function Demo() {
  return (
    <View class="gap-6">
      <AlarmAcknowledge alarms={sample.unacked} times={sample.unacked_times} />
      <AlarmAcknowledge alarms={sample.unacked} times={sample.unacked_times} variant="card" />
    </View>
  );
}
