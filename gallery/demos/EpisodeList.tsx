import { View } from "nsh";
import { EpisodeList } from "ely/media";
import { sample } from "../samples/media";

/** 1989 EpisodeList: a season's episodes: each with its still, number and title, length, and a synopsis that folds open, the watched ones ticked. */
export function Demo() {
  return (
    <View class="gap-6">
      <EpisodeList stills={[sample.frame, sample.frame, sample.frame]} titles={sample.episodes} lengths={sample.lengths} synopses={sample.synopses} watched={1} />
      <EpisodeList stills={[sample.frame, sample.frame, sample.frame]} titles={sample.episodes} lengths={sample.lengths} synopses={sample.synopses} variant="rail" />
    </View>
  );
}
