import { View, signal } from "nsh";
import { PlaybackSpeed } from "ely-nsh";

export default function PlaybackSpeedDemo() {
  const rate = signal(1);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <PlaybackSpeed label="Playback speed" value={rate()}
        onChange={({ value }) => rate.set(value)} />
    </View>
  );
}
