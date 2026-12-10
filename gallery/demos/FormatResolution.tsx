import { View } from "nsh";
import { FormatResolution } from "ely/video";
import { sample } from "../samples/video";

/** 1457 FormatResolution: the recording format: the resolution from a menu, the frame rate, and the codec with what each is for. */
export function Demo() {
  return (
    <View class="gap-6">
      <FormatResolution resolutions={sample.resolutions} codecs={sample.codecs} uses={sample.codec_uses} />
      <FormatResolution resolutions={sample.resolutions} codecs={sample.codecs} uses={sample.codec_uses} variant="card" />
    </View>
  );
}
