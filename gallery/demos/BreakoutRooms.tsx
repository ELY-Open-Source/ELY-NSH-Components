import { View } from "nsh";
import { BreakoutRooms } from "ely/education";
import { sample } from "../samples/education";

/** 0955 BreakoutRooms: splitting the class into rooms: each room a column with its students as cards that can be moved between rooms, the time the rooms run for, and keys to shuffle and open them. */
export function Demo() {
  return (
    <View class="gap-6">
      <BreakoutRooms rooms={sample.rooms} students={sample.room_students} lanes={sample.room_lanes} minutes={12} />
      <BreakoutRooms rooms={sample.rooms} students={sample.room_students} lanes={sample.room_lanes} minutes={20} variant="lanes" />
    </View>
  );
}
