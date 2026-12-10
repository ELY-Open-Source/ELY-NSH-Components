import { View } from "nsh";
import { RecentlyViewed } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0603 RecentlyViewed: the products looked at lately as a strip of thumbnails, newest first, cleared in one press to an empty note. */
export function Demo() {
  return (
    <View class="gap-6">
      <RecentlyViewed titles={sample.products} photos={sample.photos} />
      <RecentlyViewed titles={sample.products} photos={sample.photos} variant="film" />
    </View>
  );
}
