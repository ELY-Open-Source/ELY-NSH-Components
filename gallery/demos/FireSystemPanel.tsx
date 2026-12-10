import { View } from "nsh";
import { FireSystemPanel } from "ely/industry";
import { sample } from "../samples/industry";

/** 2277 FireSystemPanel: the fire alarm panel: the latest events on its display, each zone lit when in fire, and the panel keys to silence, reset or evacuate. */
export function Demo() {
  return (
    <View class="gap-6">
      <FireSystemPanel zones={sample.fire_zones} fire={[]} events={sample.fire_quiet} />
      <FireSystemPanel zones={sample.fire_zones} fire={[2]} events={sample.fire_events} variant="reflective" />
    </View>
  );
}
