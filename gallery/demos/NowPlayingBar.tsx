import { View } from "nsh";
import { NowPlayingBar } from "ely/audio";
import { sample } from "../samples/audio";

/** 1368 NowPlayingBar: the bar along the bottom while music plays: the cover, the track and artist, play and the playhead, and the volume. */
export function Demo() {
  return (
    <View class="gap-6">
      <NowPlayingBar cover={sample.cover} title="Night Drive" artist="Halden" at={74} duration={212} playing volume={0.7} />
      <NowPlayingBar cover={sample.cover} title="Low Tide" artist="Mira Vos" at={12} duration={185} volume={0.4} variant="float" />
    </View>
  );
}
