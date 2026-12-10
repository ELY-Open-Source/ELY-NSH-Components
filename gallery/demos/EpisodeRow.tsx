import { View } from "nsh";
import { EpisodeRow } from "ely/media";
import { sample } from "../samples/media";

/** 1996 EpisodeRow: one episode in a list: a play key, the title with date and length, a bar of how much is played, a download key and a more key. */
export function Demo() {
  return (
    <View class="gap-6">
      <EpisodeRow title={sample.episode_titles[0]} date={sample.dates[0]} length="48 min" played={0.4} />
      <EpisodeRow title={sample.episode_titles[1]} date={sample.dates[1]} length="1 h 12 min" played={1} playing={true} variant="cells" />
    </View>
  );
}
