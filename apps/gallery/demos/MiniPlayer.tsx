import { View } from "nsh";
import { MiniPlayer } from "ely-nsh";

export default function MiniPlayerDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <MiniPlayer src="https://raw.githubusercontent.com/ELY-Open-Source/ELY-NSH-Components/main/apps/gallery/assets/drive.m4a" title="Low tide" />
    </View>
  );
}
