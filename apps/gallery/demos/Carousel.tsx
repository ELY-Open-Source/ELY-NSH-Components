import { View, signal } from "nsh";
import { Carousel } from "ely-nsh";
import knob from "../assets/knob.png";
import fader from "../assets/fader.png";
import pads from "../assets/pads.png";

const slides = [
  { src: knob, caption: "Rotary knob" },
  { src: fader, caption: "Vertical fader" },
  { src: pads, caption: "Pad grid" },
];

export default function CarouselDemo() {
  const index = signal(0);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Carousel label="Studio prints" slides={slides} index={index()} onChange={({ value }) => index.set(value)} />
    </View>
  );
}
