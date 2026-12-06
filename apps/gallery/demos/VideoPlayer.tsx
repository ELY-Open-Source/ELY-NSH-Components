import { View } from "nsh";
import { VideoPlayer } from "ely-nsh";

export default function VideoPlayerDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <VideoPlayer src="https://raw.githubusercontent.com/ELY-Open-Source/ELY-NSH-Components/main/apps/gallery/assets/trace.mp4" title="Oscilloscope trace" />
    </View>
  );
}
