import { mount, reduceMotion, Scroll } from "nsh";
import Market from "../gallery/demos/DataTable";
import Envelope from "../gallery/demos/Dialog";
import Faders from "../gallery/demos/Fader";
import Knobs from "../gallery/demos/Knob";
import Scopes from "../gallery/demos/Oscilloscope";

function App() {
  return (
    <Scroll testID="gate" class="flex-1 bg-background" contentStyle={{ alignItems: "center", gap: 36, padding: 36 }}>
      <Knobs />
      <Envelope />
      <Scopes />
      <Faders />
      <Market />
    </Scroll>
  );
}

// The bench reads whether reduced motion would land its animations at once.
console.log(`@@bench motion ${reduceMotion() ? "reduced" : "full"}`);

mount(App);
