import { View } from "nsh";
import { HomeOverview } from "ely/home";
import { sample } from "../samples/home";

/** 1520 HomeOverview: the home at a glance: its name, the readings that matter, and a card for each room to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <HomeOverview name="Maple House" values={sample.home_values} rooms={sample.rooms} details={sample.room_details} />
      <HomeOverview name="Lake Cabin" values={sample.home_values} rooms={sample.rooms} details={sample.room_details} variant="ink" />
    </View>
  );
}
