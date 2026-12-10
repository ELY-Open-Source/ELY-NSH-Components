import { View } from "nsh";
import { AlarmPriorityBadge } from "ely/industry";

/** 2264 AlarmPriorityBadge: an alarm's priority as a badge: the priority named with how many stand at it, a lamp lit while any are unacknowledged, and what the priority asks of the operator. */
export function Demo() {
  return (
    <View class="gap-6">
      <AlarmPriorityBadge priority={0} count={1} lit variant="accent" />
      <AlarmPriorityBadge priority={2} count={6} />
    </View>
  );
}
