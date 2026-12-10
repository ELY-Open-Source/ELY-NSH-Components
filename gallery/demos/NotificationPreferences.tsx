import { View } from "nsh";
import { NotificationPreferences } from "ely/finance";

/** 0472 NotificationPreferences: which events reach which channels: a switch row per event and channel, quiet hours set at the foot. */
export function Demo() {
  return (
    <View class="gap-6">
      <NotificationPreferences values={[[0, 1], [0], [1, 2], [0]]} quiet={["22:00", "07:00"]} />
      <NotificationPreferences values={[[0], [0, 1, 2], [], [2]]} quiet={["23:00", "06:30"]} variant="dot" />
    </View>
  );
}
