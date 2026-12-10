import { View } from "nsh";
import { ScreenTimeLimit } from "ely/social";

/** 1948 ScreenTimeLimit: time spent in the app: the last week's minutes as bars, today's share of the limit on a ring, the daily limit, and a reminder switch. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScreenTimeLimit minutes={[42, 65, 38, 90, 71, 120, 55]} today={48} limit={60} />
      <ScreenTimeLimit minutes={[12, 8, 20, 15, 9, 30, 11]} today={11} limit={30} variant="segments" />
    </View>
  );
}
