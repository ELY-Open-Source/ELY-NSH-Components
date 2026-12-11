import { View } from "nsh";
import { ShelterLocations } from "ely/gov";
import { sample } from "../samples/gov";

/** 2454 ShelterLocations: the emergency shelters: how full they are together, and each shelter as a card with its free places and address, to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShelterLocations shelters={sample.shelters} addresses={sample.shelter_addresses} capacity={[400, 250, 800, 120]} taken={[150, 240, 310, 20]} />
      <ShelterLocations shelters={sample.shelters} addresses={sample.shelter_addresses} capacity={[400, 250, 800, 120]} taken={[150, 240, 310, 20]} variant="masonry" />
    </View>
  );
}
