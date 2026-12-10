import { View } from "nsh";
import { AddDeviceWizard } from "ely/home";

/** 1596 AddDeviceWizard: adding a device step by step: pick the kind, put it in pairing mode, find it, name it, with what to do on each step. */
export function Demo() {
  return (
    <View class="gap-6">
      <AddDeviceWizard value={0} />
      <AddDeviceWizard value={2} variant="numbered" />
    </View>
  );
}
