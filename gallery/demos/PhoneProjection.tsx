import { View } from "nsh";
import { PhoneProjection } from "ely/car";
import { sample } from "../samples/car";

/** 1656 PhoneProjection: the way into phone mirroring: whether a phone is linked, the phones the car knows, and a key to connect. */
export function Demo() {
  return (
    <View class="gap-6">
      <PhoneProjection phones={sample.phones} value={0} connected />
      <PhoneProjection phones={sample.phones} value={1} loading variant="card" />
    </View>
  );
}
