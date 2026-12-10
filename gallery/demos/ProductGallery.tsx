import { View } from "nsh";
import { ProductGallery } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0591 ProductGallery: a product's photos as one large frame that slides between shots, the shots as a strip under it, a press opening the shot full screen. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProductGallery images={sample.photos} captions={sample.photo_captions} />
      <ProductGallery images={sample.photos} captions={sample.photo_captions} variant="peek" />
    </View>
  );
}
