import { View } from "nsh";
import { DownloadEpisode } from "ely/media";
import { sample } from "../samples/media";

/** 2002 DownloadEpisode: keeping an episode offline: a download key with the file size, then the transfer with its speed and time left, then a saved stamp and a remove key. */
export function Demo() {
  return (
    <View class="gap-6">
      <DownloadEpisode name={sample.episode_titles[0]} weight="62 MB" state={1} progress={0.45} rate={1800000} eta={19} />
      <DownloadEpisode name={sample.episode_titles[1]} weight="48 MB" state={2} variant="summary" />
    </View>
  );
}
