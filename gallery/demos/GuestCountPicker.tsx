import { View } from "nsh";
import { GuestCountPicker } from "ely/travel";

/** 1797 GuestCountPicker: who is staying: a key naming the adults, children and rooms that opens a card with a stepper for each. */
export function Demo() {
  return (
    <View class="gap-6">
      <GuestCountPicker adults={2} children={1} rooms={1} />
      <GuestCountPicker adults={4} rooms={2} variant="ink" />
    </View>
  );
}
