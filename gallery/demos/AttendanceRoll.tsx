import { View } from "nsh";
import { AttendanceRoll } from "ely/education";
import { sample } from "../samples/education";

/** 0956 AttendanceRoll: taking the register: the date, present, absent and total counts, every student with their number to tick, keys to mark all present, and a key that submits the roll. */
export function Demo() {
  return (
    <View class="gap-6">
      <AttendanceRoll date={sample.roll_date} names={sample.roll_names} numbers={sample.roll_numbers} present={sample.roll_present} />
      <AttendanceRoll date={sample.roll_date} names={sample.roll_names} numbers={sample.roll_numbers} present={sample.roll_present} variant="card" />
    </View>
  );
}
