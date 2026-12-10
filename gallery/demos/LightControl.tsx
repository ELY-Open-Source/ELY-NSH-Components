import { View } from "nsh";
import { LightControl } from "ely/home";

/** 1501 LightControl: one light: a power key with its state, and the brightness to drag. */
export function Demo() {
  return (
    <View class="gap-6">
      <LightControl name="Kitchen pendants" checked level={70} />
      <LightControl name="Hallway" level={30} variant="steps" />
    </View>
  );
}
