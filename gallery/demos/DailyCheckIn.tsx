import { View } from "nsh";
import { DailyCheckIn } from "ely/commerce";

/** 0681 DailyCheckIn: a week of check-ins as seven lamps with each day's points, the streak counted, and a check-in key for today that latches once used. */
export function Demo() {
  return (
    <View class="gap-6">
      <DailyCheckIn streak={3} points={[5, 5, 10, 10, 15, 15, 50]} />
      <DailyCheckIn streak={6} points={[5, 5, 10, 10, 15, 15, 50]} variant="signal" />
    </View>
  );
}
