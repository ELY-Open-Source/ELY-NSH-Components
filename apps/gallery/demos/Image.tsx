import { View } from "nsh";
import { Image } from "ely-nsh";
import knob from "../assets/knob.png";

export default function ImageDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Image src={knob} alt="Halftone print of a rotary knob from above" ratio={1} />
    </View>
  );
}
