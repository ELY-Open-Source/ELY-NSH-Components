import { View } from "nsh";
import { ShortsFeed } from "ely/media";
import { sample } from "../samples/media";

/** 1986 ShortsFeed: upright short videos one at a time: the player, the author and caption, a rail of like, comment and share keys, and page marks with up and down keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShortsFeed srcs={sample.shorts} authors={sample.channels} captions={sample.short_captions} />
      <ShortsFeed srcs={sample.shorts} authors={sample.channels} captions={sample.short_captions} variant="bars" />
    </View>
  );
}
