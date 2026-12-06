import { View } from "nsh";
import { AudioPlayer } from "ely-nsh";

export default function AudioPlayerDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <AudioPlayer src="https://raw.githubusercontent.com/ELY-Open-Source/ELY-NSH-Components/main/apps/gallery/assets/drive.m4a" title="Night drive" artist="Mara Linden" />
    </View>
  );
}
