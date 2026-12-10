import { View } from "nsh";
import { LockerPickupCode } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0787 LockerPickupCode: the code to open a parcel locker: big digits, the same as a QR code for the locker's reader, the locker named, the time left to collect, and a key to copy it. */
export function Demo() {
  return (
    <View class="gap-6">
      <LockerPickupCode code="482913" locker={sample.locker} expires={Date.now() + 52 * 3600e3} />
      <LockerPickupCode code="117640" locker={sample.locker} expires={Date.now() + 5 * 3600e3} variant="lcd" />
    </View>
  );
}
