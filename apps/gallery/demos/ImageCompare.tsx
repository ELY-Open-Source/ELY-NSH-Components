import { View } from "nsh";
import { ImageCompare } from "ely-nsh";
import original from "../assets/wave-original.png";
import edited from "../assets/wave-edited.png";

export default function ImageCompareDemo() {
  return (
    <View class="w-full max-w-[640px] gap-9">
      <ImageCompare label="Waveform edit" before={original} after={edited}
        beforeLabel="Original" afterLabel="Edited" />
    </View>
  );
}
