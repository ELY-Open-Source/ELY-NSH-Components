import { View } from "nsh";
import { CommunityCenter } from "ely/gov";
import { sample } from "../samples/gov";

/** 2515 CommunityCenter: booking a community centre room: the room to see, its bookings across the week, and a key to book. */
export function Demo() {
  return (
    <View class="gap-6">
      <CommunityCenter rooms={sample.rooms} room={0} start="2026-12-07" bookings={sample.room_bookings} />
      <CommunityCenter rooms={sample.rooms} room={1} start="2026-12-07" bookings={sample.room_bookings} variant="day" />
    </View>
  );
}
