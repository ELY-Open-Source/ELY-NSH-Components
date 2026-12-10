import { View } from "nsh";
import { PhotoGrid } from "ely/social";
import { sample } from "../samples/social";

/** 1886 PhotoGrid: a profile's photos as numbered plates under their count; a press opens one full screen, and a key loads the rest. */
export function Demo() {
  return (
    <View class="gap-6">
      <PhotoGrid images={sample.photos} captions={sample.photo_captions} total={86} />
      <PhotoGrid images={sample.photos} captions={sample.photo_captions} total={6} variant="strip" />
    </View>
  );
}
