import { View } from "nsh";
import { ScheduledRide } from "ely/travel";
import { sample } from "../samples/travel";

/** 1744 ScheduledRide: booking a ride for later: the day, the pickup time, a line on how early to book, and a key to schedule it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScheduledRide date={sample.ride_date} time={sample.ride_time} />
      <ScheduledRide date={sample.ride_date} time={sample.ride_time} variant="period" />
    </View>
  );
}
