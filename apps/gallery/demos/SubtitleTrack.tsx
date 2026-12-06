import { View, signal } from "nsh";
import { SubtitleTrack } from "ely-nsh";

export default function SubtitleTrackDemo() {
  const track = signal("");
  return (
    <View class="w-full max-w-[320px] gap-9">
      <SubtitleTrack label="Lyrics" tracks={["English", "Spanish", "German"]} value={track()}
        onChange={({ value }) => track.set(value)} />
    </View>
  );
}
