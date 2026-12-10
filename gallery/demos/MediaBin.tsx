import { View } from "nsh";
import { MediaBin } from "ely/video";
import { sample } from "../samples/video";

/** 1425 MediaBin: the project's media bin: the folder trail, the bins and clips in it with size, date and kind, and a key to import. */
export function Demo() {
  return (
    <View class="gap-6">
      <MediaBin path={sample.bin_path} bins={sample.bins} clips={sample.bin_clips} />
      <MediaBin path={sample.bin_path} bins={sample.bins} clips={sample.bin_clips} variant="grid" />
    </View>
  );
}
