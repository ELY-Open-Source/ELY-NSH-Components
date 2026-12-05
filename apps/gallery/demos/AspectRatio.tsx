import { View } from "nsh";
import { AspectRatio, Image } from "ely-nsh";
import knob from "../assets/knob.png";

export default function AspectRatioDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <AspectRatio ratio={16 / 9}>
        <Image src={knob} alt="Halftone knob print in a 16:9 frame" ratio={16 / 9} />
      </AspectRatio>
    </View>
  );
}
