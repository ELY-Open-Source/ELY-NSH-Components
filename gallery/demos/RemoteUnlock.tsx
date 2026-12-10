import { View } from "nsh";
import { RemoteUnlock } from "ely/car";
import { sample } from "../samples/car";

/** 1711 RemoteUnlock: locking from the phone: a lamp for the locks, a key held to lock or unlock, and how long ago that last happened. */
export function Demo() {
  return (
    <View class="gap-6">
      <RemoteUnlock checked since={sample.lock_since} />
      <RemoteUnlock since={sample.lock_since} variant="stamp" />
    </View>
  );
}
