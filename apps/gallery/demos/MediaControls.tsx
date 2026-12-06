import { View, signal } from "nsh";
import { MediaControls } from "ely-nsh";

export default function MediaControlsDemo() {
  const playing = signal(false);
  const at = signal(74);
  const level = signal(0.8);
  const full = signal(false);
  return (
    <View class="w-full max-w-[640px] gap-9">
      <MediaControls label="Night drive" playing={playing()} position={at()} length={212}
        volume={level()} expanded={full()}
        onPlaying={({ value }) => playing.set(value)} onSeek={({ value }) => at.set(value)}
        onVolume={({ value }) => level.set(value)} onExpand={({ value }) => full.set(value)} />
    </View>
  );
}
