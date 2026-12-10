import { View } from "nsh";
import { InlineGallery } from "ely/media";
import { sample } from "../samples/media";

/** 1962 InlineGallery: a set of pictures inside a story: numbered plates in a strip or grid with a count, each opening in the lightbox. */
export function Demo() {
  return (
    <View class="gap-6">
      <InlineGallery title={sample.gallery_title} images={sample.photos} captions={sample.photo_captions} />
      <InlineGallery title={sample.gallery_title} images={sample.photos} captions={sample.photo_captions} variant="grid" />
    </View>
  );
}
