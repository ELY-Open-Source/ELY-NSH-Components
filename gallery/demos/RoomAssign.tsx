import { View } from "nsh";
import { RoomAssign } from "ely/home";
import { sample } from "../samples/home";

/** 1608 RoomAssign: the room a device belongs to, chosen from a list, with a key to make a new room. */
export function Demo() {
  return (
    <View class="gap-6">
      <RoomAssign rooms={sample.rooms} room="1" />
      <RoomAssign rooms={sample.rooms} room="0" variant="quiet" />
    </View>
  );
}
