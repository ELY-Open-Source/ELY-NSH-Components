import { View } from "nsh";
import { PhotoCarousel } from "ely/travel";
import { sample } from "../samples/travel";

/** 1813 PhotoCarousel: a place's photos: the large one that swipes, and every photo as a strip under it that opens full screen. */
export function Demo() {
  return (
    <View class="gap-6">
      <PhotoCarousel images={sample.place_photos} captions={sample.place_captions} />
      <PhotoCarousel images={sample.place_photos} captions={sample.place_captions} value={2} variant="peek" />
    </View>
  );
}
