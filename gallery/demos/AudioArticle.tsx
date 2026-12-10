import { View } from "nsh";
import { AudioArticle } from "ely/media";
import { sample } from "../samples/media";

/** 1970 AudioArticle: a story read aloud: the narrator and length over a waveform deck, and the reading speed. */
export function Demo() {
  return (
    <View class="gap-6">
      <AudioArticle src={sample.audio} title={sample.headline} narrator={sample.authors[0]} length="7 min" peaks={sample.peaks} />
      <AudioArticle src={sample.audio} title={sample.headline} narrator={sample.authors[1]} length="7 min" peaks={sample.peaks} variant="strip" />
    </View>
  );
}
