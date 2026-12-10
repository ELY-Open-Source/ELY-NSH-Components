import { View } from "nsh";
import { RoomSelector } from "ely/travel";
import { sample } from "../samples/travel";

/** 1795 RoomSelector: choosing a room: a tab per room type with what it has, the price a night for the tab shown, and a key to reserve it. */
export function Demo() {
  return (
    <View class="gap-6">
      <RoomSelector rooms={sample.rooms} details={sample.room_details} prices={sample.room_prices} />
      <RoomSelector rooms={sample.rooms} details={sample.room_details} prices={sample.room_prices} value={1} variant="folder" />
    </View>
  );
}
