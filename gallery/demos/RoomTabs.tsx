import { View } from "nsh";
import { RoomTabs } from "ely/home";
import { sample } from "../samples/home";

/** 1522 RoomTabs: the rooms as tabs over a line on each room, with a count of its devices on in the strip above. */
export function Demo() {
  return (
    <View class="gap-6">
      <RoomTabs rooms={sample.rooms} counts={sample.room_counts} summaries={sample.room_details} current={0} />
      <RoomTabs rooms={sample.rooms} counts={sample.room_counts} summaries={sample.room_details} current={1} variant="folder" />
    </View>
  );
}
