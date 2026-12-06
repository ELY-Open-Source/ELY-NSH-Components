import { View } from "nsh";
import { ImageCropper } from "ely-nsh";
import knob from "../assets/knob.png";

export default function ImageCropperDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <ImageCropper label="Cover art" src={knob} />
    </View>
  );
}
