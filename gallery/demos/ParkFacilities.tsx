import { View } from "nsh";
import { ParkFacilities } from "ely/gov";
import { sample } from "../samples/gov";

/** 2513 ParkFacilities: what a park offers: the parks as tabs, the chosen park's photo, and its facilities with their opening hours. */
export function Demo() {
  return (
    <View class="gap-6">
      <ParkFacilities parks={sample.parks} photos={sample.park_photos} facilities={sample.park_facilities} hours={sample.facility_hours} />
      <ParkFacilities parks={sample.parks} photos={sample.park_photos} facilities={sample.park_facilities} hours={sample.facility_hours} variant="bleed" />
    </View>
  );
}
