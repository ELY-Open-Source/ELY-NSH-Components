import { View } from "nsh";
import { VideoFrame } from "ely-nsh";

export default function VideoFrameDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <VideoFrame src="https://raw.githubusercontent.com/ELY-Open-Source/ELY-NSH-Components/main/apps/gallery/assets/trace.mp4" label="Oscilloscope trace" ratio={16 / 9} />
    </View>
  );
}
