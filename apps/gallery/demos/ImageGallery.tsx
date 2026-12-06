import { View } from "nsh";
import { ImageGallery } from "ely-nsh";
import knob from "../assets/knob.png";
import fader from "../assets/fader.png";
import pads from "../assets/pads.png";
import cables from "../assets/cables.png";
import desk from "../assets/desk.png";
import monitor from "../assets/monitor.png";

const images = [
  { src: knob, caption: "Rotary knob" },
  { src: fader, caption: "Vertical fader" },
  { src: pads, caption: "Pad grid" },
  { src: cables, caption: "Patch cables" },
  { src: desk, caption: "Mixing desk" },
  { src: monitor, caption: "Studio monitor" },
];

export default function ImageGalleryDemo() {
  return (
    <View class="w-full max-w-[640px] gap-9">
      <ImageGallery label="Studio gear" images={images} />
    </View>
  );
}
