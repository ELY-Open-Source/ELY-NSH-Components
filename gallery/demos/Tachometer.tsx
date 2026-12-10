import { View } from "nsh";
import { Tachometer } from "ely/car";

/** 1616 Tachometer: the engine speed on a needle gauge in thousands, with shift lamps that fill toward the redline. */
export function Demo() {
  return (
    <View class="gap-6">
      <Tachometer rpm={3200} redline={6500} />
      <Tachometer rpm={6100} redline={6500} variant="ink" />
    </View>
  );
}
