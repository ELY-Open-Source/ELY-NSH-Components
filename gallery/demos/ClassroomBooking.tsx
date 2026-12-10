import { View } from "nsh";
import { ClassroomBooking } from "ely/education";
import { sample } from "../samples/education";

/** 1017 ClassroomBooking: booking a room: the room from a menu, the day on a calendar, the period, the number of people, the equipment needed, and a key that books it once a room and day are set. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClassroomBooking rooms={sample.rooms_list} taken={[1, 4]} />
      <ClassroomBooking rooms={sample.rooms_list} taken={[]} variant="plain" />
    </View>
  );
}
