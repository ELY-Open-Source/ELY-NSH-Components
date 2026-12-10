import { View } from "nsh";
import { ActiveSessions } from "ely/social";
import { sample } from "../samples/social";

/** 1956 ActiveSessions: where you are signed in: each device with its place and last use, this one stamped, a sign-out key for each and a held key that signs out all the others. */
export function Demo() {
  return (
    <View class="gap-6">
      <ActiveSessions devices={sample.devices} places={sample.device_places} times={sample.device_times} current={0} />
      <ActiveSessions devices={sample.devices} places={sample.device_places} times={sample.device_times} current={2} variant="striped" />
    </View>
  );
}
