import { View } from "nsh";
import { SubtitleSettings } from "ely/game";
import { sample } from "../samples/game";

/** 2100 SubtitleSettings: subtitle settings: subtitles on or off, the text size, the backing's opacity, speaker names, and a live preview line. */
export function Demo() {
  return (
    <View class="gap-6">
      <SubtitleSettings scale={1} backing={60} options={sample.subtitle_on} sample={sample.lines[0]} />
      <SubtitleSettings scale={3} backing={90} sample={sample.lines[1]} variant="transcript" />
    </View>
  );
}
