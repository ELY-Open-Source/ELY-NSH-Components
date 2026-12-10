import { View } from "nsh";
import { StickerPicker } from "ely/social";
import { sample } from "../samples/social";

/** 1858 StickerPicker: sticker packs in tabs over a grid of stickers, a search line on top, and the recent ones first. */
export function Demo() {
  return (
    <View class="gap-6">
      <StickerPicker packs={sample.sticker_packs} stickers={sample.stickers} names={sample.sticker_names} />
      <StickerPicker packs={sample.sticker_packs} stickers={sample.stickers} names={sample.sticker_names} variant="strip" />
    </View>
  );
}
