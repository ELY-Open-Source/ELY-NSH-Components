import { View } from "nsh";
import { PodcastPlayer } from "ely/car";
import { sample } from "../samples/car";

/** 1657 PodcastPlayer: an episode on a deck with its waveform and transport, and the speed to play it at. */
export function Demo() {
  return (
    <View class="gap-6">
      <PodcastPlayer src={sample.podcast_src} title={sample.podcast_title} show={sample.podcast_show} peaks={sample.podcast_peaks} speed={1} />
      <PodcastPlayer src={sample.podcast_src} title={sample.podcast_title} show={sample.podcast_show} peaks={sample.podcast_peaks} speed={1.5} variant="strip" />
    </View>
  );
}
