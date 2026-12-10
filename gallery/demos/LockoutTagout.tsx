import { View } from "nsh";
import { LockoutTagout } from "ely/industry";
import { sample } from "../samples/industry";

/** 2216 LockoutTagout: lockout and tagout: the equipment, each isolation point to lock, the people with a lock on, and a key held to apply the locks. */
export function Demo() {
  return (
    <View class="gap-6">
      <LockoutTagout name="Mixer 2" points={sample.iso_points} owners={sample.lock_owners} />
      <LockoutTagout name="Press 4" points={sample.iso_points} owners={sample.lock_owners} locked variant="card" />
    </View>
  );
}
