import { View } from "nsh";
import { Thumbnail } from "ely-nsh";
import knob from "../assets/knob.png";

export default function ThumbnailDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Thumbnail src={knob} alt="Cropped halftone knob print" />
    </View>
  );
}
