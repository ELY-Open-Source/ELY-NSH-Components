import { View } from "nsh";
import { CurtainControl } from "ely/home";

/** 1508 CurtainControl: a curtain or blind: how far it is open, and keys to open, stop or close it. */
export function Demo() {
  return (
    <View class="gap-6">
      <CurtainControl name="Bay window" position={50} />
      <CurtainControl name="Bedroom blind" position={0} variant="steps" />
    </View>
  );
}
