import { signal, View } from "nsh";
import { CriticalValueAlert } from "ely/medical";
import { Button } from "ely/ui";
import { sample } from "../samples/medical";

/** 0879 CriticalValueAlert: a critical lab value that must be acknowledged: the test and value large in a dialog that cannot be waved away, when it was reported, a hold to acknowledge, and a key to call the lab back. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.open_dialog} onPress={() => open.set(true)} />
      <CriticalValueAlert open={open()} test={sample.lab_tests[2]} value={6.8} unit="mmol/L" reported="09:42" onAcknowledge={() => open.set(false)} />
    </View>
  );
}
