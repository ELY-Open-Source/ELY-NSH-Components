import { signal, View } from "nsh";
import { DeviceSharing } from "ely/home";
import { Button } from "ely/ui";
import { sample } from "../samples/home";

/** 1610 DeviceSharing: who else can use a device, and a share sheet to give someone a link with view or control access. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.share_open} onPress={() => open.set(true)} />
      <DeviceSharing names={sample.members} link="https://home.example/s/42" open={open()} onClose={() => open.set(false)} />
      <DeviceSharing names={sample.members} link="https://home.example/s/42" variant="inline" />
    </View>
  );
}
