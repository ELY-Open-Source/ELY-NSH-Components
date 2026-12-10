import { View } from "nsh";
import { VehicleCheckPhotos } from "ely/travel";
import { sample } from "../samples/travel";

/** 1778 VehicleCheckPhotos: photos of the car before driving: the sides to shoot as steps, the photos taken so far, and a key to add the next. */
export function Demo() {
  return (
    <View class="gap-6">
      <VehicleCheckPhotos images={sample.check_photos} />
      <VehicleCheckPhotos images={sample.check_photos} variant="strip" />
    </View>
  );
}
