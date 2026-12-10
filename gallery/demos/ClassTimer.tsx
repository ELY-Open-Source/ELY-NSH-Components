import { View } from "nsh";
import { ClassTimer } from "ely/education";
import { sample } from "../samples/education";

/** 0961 ClassTimer: a timer for an activity: what it is for, the time left in large keycaps, keys for common lengths that start it, and a key to stop it early. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClassTimer activity={sample.timer_activities[0]} ends={Date.now() + 300000} />
      <ClassTimer activity={sample.timer_activities[1]} ends={0} variant="inline" />
    </View>
  );
}
