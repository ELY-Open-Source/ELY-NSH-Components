import { View } from "nsh";
import { FullscreenPlayer } from "ely/audio";
import { sample } from "../samples/audio";

/** 1369 FullscreenPlayer: the player filling the screen: the cover at full width, the track and artist, and the player with its wave and keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <FullscreenPlayer src={sample.take} cover={sample.cover} title="Night Drive" artist="Halden" peaks={sample.track_peaks} />
      <FullscreenPlayer src={sample.take} cover={sample.cover} title="Low Tide" artist="Mira Vos" peaks={sample.track_peaks} variant="strip" />
    </View>
  );
}
