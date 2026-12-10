import { View } from "nsh";
import { ManualAutoSwitch } from "ely/industry";

/** 2199 ManualAutoSwitch: a manual, auto or cascade selector: a stepped knob for the mode, what the chosen mode means, and a lamp when the selector is held. */
export function Demo() {
  return (
    <View class="gap-6">
      <ManualAutoSwitch tag="FIC-12" mode={1} />
      <ManualAutoSwitch tag="SC-3 Drive" mode={0} locked variant="inverse" />
    </View>
  );
}
