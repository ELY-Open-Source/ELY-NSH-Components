import { View } from "nsh";
import { LicensePlateHits } from "ely/gov";
import { sample } from "../samples/gov";

/** 2495 LicensePlateHits: number plate hits from the road cameras: how many are new, each hit with camera, time and watch list, and the chosen hit's photo with a dispatch key. */
export function Demo() {
  return (
    <View class="gap-6">
      <LicensePlateHits plates={sample.plates} lines={sample.hit_lines} photos={sample.plate_photos} />
      <LicensePlateHits plates={sample.plates} lines={sample.hit_lines} photos={sample.plate_photos} variant="film" />
    </View>
  );
}
