import { View } from "nsh";
import { MediaLibrary } from "ely/media";
import { sample } from "../samples/media";

/** 2056 MediaLibrary: the newsroom's pictures and clips: a search, a kind filter, the assets in a grid with captions, and a drop area to add more. */
export function Demo() {
  return (
    <View class="gap-6">
      <MediaLibrary images={sample.assets} captions={sample.asset_captions} />
      <MediaLibrary images={sample.assets} captions={sample.asset_captions} variant="strip" />
    </View>
  );
}
