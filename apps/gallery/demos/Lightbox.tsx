import { View, signal } from "nsh";
import { Button, Lightbox } from "ely-nsh";
import knob from "../assets/knob.png";
import fader from "../assets/fader.png";
import pads from "../assets/pads.png";

const images = [
  { src: knob, caption: "Rotary knob from above" },
  { src: fader, caption: "Vertical fader with cap" },
  { src: pads, caption: "Pad grid with one pad pressed" },
];

export default function LightboxDemo() {
  const open = signal(false);
  const index = signal(0);
  return (
    <View class="gap-9">
      <Button label="Prints" onPress={() => { index.set(0); open.set(true); }} />
      <Lightbox open={open()} images={images} index={index()}
        onChange={({ value }) => index.set(value)} onClose={() => open.set(false)} />
    </View>
  );
}
