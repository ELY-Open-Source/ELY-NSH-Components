import { View } from "nsh";
import { ZoomControl } from "ely/audio";

/** 1284 ZoomControl: the timeline's zoom: out and in keys around a slider, the zoom as a percentage, and a key to fit the whole song. */
export function Demo() {
  return (
    <View class="gap-6">
      <ZoomControl value={100} min={25} max={800} />
      <ZoomControl value={200} min={25} max={800} variant="steps" />
    </View>
  );
}
