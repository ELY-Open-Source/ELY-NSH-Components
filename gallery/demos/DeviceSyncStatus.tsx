import { View } from "nsh";
import { DeviceSyncStatus } from "ely/medical";
import { sample } from "../samples/medical";

/** 0925 DeviceSyncStatus: paired health devices: one picked, its battery, signal, sync lamp and last sync shown, and a key to sync it now. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeviceSyncStatus devices={sample.devices} battery={[0.82, 0.35, 0.6]} signal={[4, 2, 3]} last={sample.device_last} running={false} />
      <DeviceSyncStatus devices={sample.devices} battery={[0.82, 0.35, 0.6]} signal={[4, 2, 3]} last={sample.device_last} running={true} variant="bar" />
    </View>
  );
}
