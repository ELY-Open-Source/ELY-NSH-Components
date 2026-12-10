import { View } from "nsh";
import { AuxReturn } from "ely/audio";
import { sample } from "../samples/audio";

/** 1299 AuxReturn: an effect return channel: its name, the effect it runs, a double knob for level and pan, and a mute key. */
export function Demo() {
  return (
    <View class="gap-6">
      <AuxReturn name={sample.send_names[0]} effects={sample.reverb_types} effect={1} level={0.6} pan={0.5} />
      <AuxReturn name={sample.send_names[1]} effects={sample.reverb_types} level={0.4} pan={0.3} variant="inset" />
    </View>
  );
}
