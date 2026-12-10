import { View } from "nsh";
import { CheckInReminder } from "ely/travel";
import { sample } from "../samples/travel";

/** 1834 CheckInReminder: time to check in: a notice for the flight with keys to check in or wait, its lamp while unread, and a countdown to when check-in opens. */
export function Demo() {
  return (
    <View class="gap-6">
      <CheckInReminder flight={sample.checkin_flight} opens={sample.checkin_opens} lit />
      <CheckInReminder flight={sample.checkin_flight} opens={sample.checkin_opens} variant="row" />
    </View>
  );
}
